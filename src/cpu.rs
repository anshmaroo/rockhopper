use std::collections::HashMap;

use crate::calendar::Calendar;
use crate::config::{CoreConfig, OpTiming, Unit};
use crate::edge::{Edge, Step, Why, latest};
use crate::isa::{Inst, Reg};
use crate::pool::Pool;
use crate::run::Run;

#[derive(Clone, Debug)]
pub struct InstTiming {
    pub inst: Inst,
    pub fetch: Step,
    pub dispatch: Step,
    pub issue: Step,
    pub result_ready: u64,
    pub commit: Step,
}

pub fn simulate(cfg: &CoreConfig, program: impl IntoIterator<Item = Inst>) -> Result<Run, String> {
    let mut cpu = Cpu::new(cfg.clone())?;
    let mut insts = Vec::new();
    for inst in program {
        insts.push(cpu.step(inst)?);
    }
    Ok(Run { insts })
}

pub struct Cpu {
    cfg: CoreConfig,
    fetch_bandwidth: Pool,
    fetch_buffer: Pool,
    dispatch_bandwidth: Pool,
    rob: Pool,
    iq: Pool,
    free_phys_regs: Pool,
    commit_bandwidth: Pool,
    units: HashMap<Unit, Calendar>,
    reg_ready_cycles: HashMap<Reg, u64>,
    prev: PrevInst,
}

#[derive(Clone, Copy, Debug, Default)]
struct PrevInst {
    fetch: u64,
    dispatch: u64,
    issue: u64,
    commit: u64,
}

impl Cpu {
    pub fn new(cfg: CoreConfig) -> Result<Self, String> {
        cfg.validate()?;
        let units = Unit::ALL.map(|unit| (unit, Calendar::new(cfg.unit_copies[unit])));
        Ok(Self {
            fetch_bandwidth: Pool::new(cfg.fetch_width),
            fetch_buffer: Pool::new(cfg.fetch_buffer_entries),
            dispatch_bandwidth: Pool::new(cfg.dispatch_width),
            rob: Pool::new(cfg.rob_entries),
            iq: Pool::new(cfg.iq_entries),
            free_phys_regs: Pool::new(cfg.phys_regs - cfg.arch_regs),
            commit_bandwidth: Pool::new(cfg.commit_width),
            units: HashMap::from(units),
            reg_ready_cycles: HashMap::new(),
            prev: PrevInst::default(),
            cfg,
        })
    }

    pub fn step(&mut self, inst: Inst) -> Result<InstTiming, String> {
        self.check_registers(&inst)?;
        let op = self.cfg.op_timing[inst.op];
        let fetch = self.fetch_time();
        let dispatch = self.dispatch_time(&inst, fetch.at);
        let issue = self.issue_time(&inst, op, dispatch.at);
        let result_ready = issue.at + op.latency;
        let commit = self.commit_time(result_ready);
        let timing = InstTiming { inst, fetch, dispatch, issue, result_ready, commit };
        self.record(&timing, op);
        Ok(timing)
    }

    fn check_registers(&self, inst: &Inst) -> Result<(), String> {
        match inst.dst.iter().chain(&inst.srcs).find(|reg| reg.0 >= self.cfg.arch_regs) {
            Some(reg) => Err(format!("{inst}: {reg} is past the last architectural register")),
            None => Ok(()),
        }
    }

    fn fetch_time(&self) -> Step {
        // fetch has no earlier step, so its no-stall time is the next free fetch slot
        latest([
            Edge::new(in_order_slot(self.prev.fetch, &self.fetch_bandwidth), Why::NoStall),
            Edge::new(self.fetch_buffer.next_free_cycle(), Why::FetchBufferFull),
        ])
    }

    fn dispatch_time(&self, inst: &Inst, fetched: u64) -> Step {
        let mut edges = vec![
            Edge::new(fetched + self.cfg.icache_latency, Why::NoStall),
            Edge::new(self.rob.next_free_cycle(), Why::RobFull),
            Edge::new(self.iq.next_free_cycle(), Why::IqFull),
        ];
        if inst.dst.is_some() {
            edges.push(Edge::new(self.free_phys_regs.next_free_cycle(), Why::NoFreeRegister));
        }
        let next_slot = in_order_slot(self.prev.dispatch, &self.dispatch_bandwidth);
        edges.push(Edge::new(next_slot, Why::InOrderDispatch));
        latest(edges)
    }

    fn issue_time(&self, inst: &Inst, op: OpTiming, dispatched: u64) -> Step {
        let mut edges =
            vec![Edge::new(dispatched + self.cfg.dispatch_to_issue_latency, Why::NoStall)];
        for &src in &inst.srcs {
            edges.push(Edge::new(self.ready_cycle(src), Why::Operand(src)));
        }
        if self.cfg.in_order_issue {
            edges.push(Edge::new(self.prev.issue, Why::InOrderIssue));
        }
        let ready_to_issue = edges.iter().map(|edge| edge.at).max().unwrap();
        let unit_free = self.units[&op.unit].earliest_free(ready_to_issue, op.busy_cycles());
        edges.push(Edge::new(unit_free, Why::UnitBusy(op.unit)));
        latest(edges)
    }

    fn commit_time(&self, result_ready: u64) -> Step {
        latest([
            Edge::new(result_ready + self.cfg.complete_to_commit_latency, Why::NoStall),
            Edge::new(in_order_slot(self.prev.commit, &self.commit_bandwidth), Why::InOrderCommit),
        ])
    }

    fn record(&mut self, t: &InstTiming, op: OpTiming) {
        let (fetch, dispatch, issue, commit) = (t.fetch.at, t.dispatch.at, t.issue.at, t.commit.at);
        self.fetch_bandwidth.hold_one_cycle(fetch);
        self.fetch_buffer.hold(fetch, dispatch);
        self.dispatch_bandwidth.hold_one_cycle(dispatch);
        self.rob.hold(dispatch, commit);
        self.iq.hold(dispatch, issue);
        if let Some(dst) = t.inst.dst {
            // commit frees the destination's previous register: the same count as freeing this one
            self.free_phys_regs.hold(dispatch, commit);
            self.reg_ready_cycles.insert(dst, t.result_ready);
        }
        self.commit_bandwidth.hold_one_cycle(commit);
        self.units.get_mut(&op.unit).unwrap().reserve(issue, op.busy_cycles());
        // later instructions dispatch no earlier than this one, so they can't issue before it
        for unit in self.units.values_mut() {
            unit.forget_before(dispatch);
        }
        self.prev = PrevInst { fetch, dispatch, issue, commit };
    }

    fn ready_cycle(&self, reg: Reg) -> u64 {
        self.reg_ready_cycles.get(&reg).copied().unwrap_or(0)
    }
}

fn in_order_slot(prev: u64, bandwidth: &Pool) -> u64 {
    prev.max(bandwidth.next_free_cycle())
}
