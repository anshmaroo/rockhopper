use std::fmt;
use std::ops::{Index, IndexMut};
use std::str::FromStr;

use crate::isa::Opcode;

#[derive(Clone, Debug)]
pub struct CoreConfig {
    pub fetch_width: usize,
    pub icache_latency: u64,
    pub fetch_buffer_entries: usize,

    pub dispatch_width: usize,
    pub rob_entries: usize,
    pub iq_entries: usize,
    pub arch_regs: usize,
    pub phys_regs: usize,

    pub dispatch_to_issue_latency: u64,
    pub in_order_issue: bool,
    pub unit_copies: UnitCopies,
    pub op_timing: OpTimings,

    pub complete_to_commit_latency: u64,
    pub commit_width: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Alu,
    Mdu,
}

#[derive(Clone, Copy, Debug)]
pub struct UnitCopies {
    pub alu: usize,
    pub mdu: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct OpTiming {
    pub unit: Unit,
    pub latency: u64,
    pub pipelined: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct OpTimings {
    pub add: OpTiming,
    pub sub: OpTiming,
    pub mul: OpTiming,
    pub div: OpTiming,
}

impl CoreConfig { 
    pub fn toy() -> Self {
        Self {
            fetch_width: 1,
            icache_latency: 1,
            fetch_buffer_entries: 2,

            dispatch_width: 1,
            rob_entries: 4,
            iq_entries: 8,
            arch_regs: 32,
            phys_regs: 64,

            dispatch_to_issue_latency: 1,
            in_order_issue: false,
            unit_copies: UnitCopies { alu: 1, mdu: 1 },
            op_timing: OpTimings {
                add: OpTiming::pipelined(Unit::Alu, 1),
                sub: OpTiming::pipelined(Unit::Alu, 1),
                mul: OpTiming::pipelined(Unit::Mdu, 3),
                div: OpTiming::unpipelined(Unit::Mdu, 10),
            },

            complete_to_commit_latency: 1,
            commit_width: 1,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        let sizes = [
            ("fetch_width", self.fetch_width),
            ("fetch_buffer_entries", self.fetch_buffer_entries),
            ("dispatch_width", self.dispatch_width),
            ("rob_entries", self.rob_entries),
            ("iq_entries", self.iq_entries),
            ("commit_width", self.commit_width),
        ];
        for (field, size) in sizes {
            if size == 0 {
                return Err(format!("{field} must be at least 1"));
            }
        }
        if self.phys_regs <= self.arch_regs {
            return Err("phys_regs must be more than arch_regs".into());
        }
        for unit in Unit::ALL {
            if self.unit_copies[unit] == 0 {
                return Err(format!("unit_copies.{unit} must be at least 1"));
            }
        }
        for op in Opcode::ALL {
            if self.op_timing[op].latency == 0 {
                return Err(format!("op_timing.{op}.latency must be at least 1"));
            }
        }
        Ok(())
    }
}

impl Unit {
    pub const ALL: [Unit; 2] = [Unit::Alu, Unit::Mdu];

    pub fn name(self) -> &'static str {
        match self {
            Unit::Alu => "alu",
            Unit::Mdu => "mdu",
        }
    }
}

impl OpTiming {
    pub fn pipelined(unit: Unit, latency: u64) -> Self {
        Self { unit, latency, pipelined: true }
    }

    pub fn unpipelined(unit: Unit, latency: u64) -> Self {
        Self { unit, latency, pipelined: false }
    }

    pub fn busy_cycles(&self) -> u64 {
        if self.pipelined { 1 } else { self.latency }
    }
}

impl Index<Unit> for UnitCopies {
    type Output = usize;

    fn index(&self, unit: Unit) -> &usize {
        match unit {
            Unit::Alu => &self.alu,
            Unit::Mdu => &self.mdu,
        }
    }
}

impl IndexMut<Unit> for UnitCopies {
    fn index_mut(&mut self, unit: Unit) -> &mut usize {
        match unit {
            Unit::Alu => &mut self.alu,
            Unit::Mdu => &mut self.mdu,
        }
    }
}

impl Index<Opcode> for OpTimings {
    type Output = OpTiming;

    fn index(&self, op: Opcode) -> &OpTiming {
        match op {
            Opcode::Add => &self.add,
            Opcode::Sub => &self.sub,
            Opcode::Mul => &self.mul,
            Opcode::Div => &self.div,
        }
    }
}

impl IndexMut<Opcode> for OpTimings {
    fn index_mut(&mut self, op: Opcode) -> &mut OpTiming {
        match op {
            Opcode::Add => &mut self.add,
            Opcode::Sub => &mut self.sub,
            Opcode::Mul => &mut self.mul,
            Opcode::Div => &mut self.div,
        }
    }
}

impl FromStr for Unit {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        let known = Unit::ALL.into_iter().find(|unit| unit.name() == name);
        known.ok_or_else(|| format!("unknown unit `{name}`"))
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
