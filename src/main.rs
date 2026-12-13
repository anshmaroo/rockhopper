// usage: rockhopper [PROGRAM] [field=value ...]
//   e.g. rob_entries=8  in_order_issue=true  unit_copies.mdu=2  op_timing.div.latency=20

use rockhopper::{CoreConfig, Opcode, Unit, parse_program, simulate};

const DEMO_PROGRAM: &str = include_str!("../programs/trace.txt");
const MAX_DIAGRAM_CYCLES: u64 = 60;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut cfg = CoreConfig::toy();
    let mut program_text = DEMO_PROGRAM.to_string();
    for arg in std::env::args().skip(1) {
        match arg.split_once('=') {
            Some((field, value)) => set(&mut cfg, field, value)?,
            None => {
                program_text = std::fs::read_to_string(&arg).map_err(|e| format!("{arg}: {e}"))?
            }
        }
    }

    let run = simulate(&cfg, parse_program(&program_text)?)?;
    print!("{}", run.table());
    if run.cycles() <= MAX_DIAGRAM_CYCLES {
        println!();
        print!("{}", run.diagram());
    }
    println!();
    println!("{} instructions in {} cycles, IPC {:.2}", run.insts.len(), run.cycles(), run.ipc());
    for (why, cycles) in run.stall_totals() {
        println!("{cycles:>8} cycles stalled: {why}");
    }
    Ok(())
}

fn set(cfg: &mut CoreConfig, field: &str, value: &str) -> Result<(), String> {
    let path: Vec<&str> = field.split('.').collect();
    match path[..] {
        ["fetch_width"] => cfg.fetch_width = parse(field, value)?,
        ["icache_latency"] => cfg.icache_latency = parse(field, value)?,
        ["fetch_buffer_entries"] => cfg.fetch_buffer_entries = parse(field, value)?,
        ["dispatch_width"] => cfg.dispatch_width = parse(field, value)?,
        ["rob_entries"] => cfg.rob_entries = parse(field, value)?,
        ["iq_entries"] => cfg.iq_entries = parse(field, value)?,
        ["arch_regs"] => cfg.arch_regs = parse(field, value)?,
        ["phys_regs"] => cfg.phys_regs = parse(field, value)?,
        ["dispatch_to_issue_latency"] => cfg.dispatch_to_issue_latency = parse(field, value)?,
        ["in_order_issue"] => cfg.in_order_issue = parse(field, value)?,
        ["complete_to_commit_latency"] => cfg.complete_to_commit_latency = parse(field, value)?,
        ["commit_width"] => cfg.commit_width = parse(field, value)?,
        ["unit_copies", unit] => cfg.unit_copies[unit.parse::<Unit>()?] = parse(field, value)?,
        ["op_timing", op, part] => {
            let timing = &mut cfg.op_timing[op.parse::<Opcode>()?];
            match part {
                "unit" => timing.unit = value.parse()?,
                "latency" => timing.latency = parse(field, value)?,
                "pipelined" => timing.pipelined = parse(field, value)?,
                _ => return Err(format!("no field called `{field}`")),
            }
        }
        _ => return Err(format!("no field called `{field}`")),
    }
    Ok(())
}

fn parse<T: std::str::FromStr>(field: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{field}: can't use `{value}`"))
}
