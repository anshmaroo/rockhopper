use std::collections::HashMap;
use std::fmt::Write;

use crate::cpu::InstTiming;
use crate::edge::Why;

// some nice tracing stuff
#[derive(Clone, Debug)]
pub struct Run {
    pub insts: Vec<InstTiming>,
}

impl Run {
    pub fn cycles(&self) -> u64 {
        self.insts.iter().map(|t| t.commit.at + 1).max().unwrap_or(0)
    }

    pub fn ipc(&self) -> f64 {
        self.insts.len() as f64 / self.cycles().max(1) as f64
    }

    // one stall can cause others behind it (a full ROB fills the fetch buffer); each is counted
    pub fn stall_totals(&self) -> Vec<(&'static str, u64)> {
        let mut totals: HashMap<&'static str, u64> = HashMap::new();
        for t in &self.insts {
            for step in [&t.fetch, &t.dispatch, &t.issue, &t.commit] {
                for &(why, cycles) in &step.stalls {
                    *totals.entry(why.label()).or_default() += cycles;
                }
            }
        }
        let mut totals: Vec<_> = totals.into_iter().collect();
        totals.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        totals
    }

    pub fn table(&self) -> String {
        let w = self.inst_column_width();
        let mut out = String::new();
        let header =
            format!("{:>3}  {:<w$}{:>5}{:>5}{:>5}{:>5}{:>5}", "#", "", "F", "D", "I", "X", "C");
        writeln!(out, "{header}   stalls").unwrap();
        for (n, t) in self.insts.iter().enumerate() {
            let mut stalls = Vec::new();
            for (name, step) in
                [("F", &t.fetch), ("D", &t.dispatch), ("I", &t.issue), ("C", &t.commit)]
            {
                if !step.stalls.is_empty() {
                    stalls.push(format!("{name}: {}", describe(&step.stalls)));
                }
            }
            let (f, d, i, x, c) =
                (t.fetch.at, t.dispatch.at, t.issue.at, t.result_ready, t.commit.at);
            let row = format!("{n:>3}  {:<w$}{f:>5}{d:>5}{i:>5}{x:>5}{c:>5}", t.inst.to_string());
            writeln!(out, "{}", format!("{row}   {}", stalls.join("; ")).trim_end()).unwrap();
        }
        out
    }

    pub fn diagram(&self) -> String {
        let w = self.inst_column_width();
        let cycles = self.cycles() as usize;
        let mut out = format!("{:<1$}", "cycle", w + 5);
        for cycle in 0..cycles {
            write!(out, "{cycle:>3}").unwrap();
        }
        out.push('\n');
        for (n, t) in self.insts.iter().enumerate() {
            let mut row = vec![' '; cycles];
            let waiting_spans = [
                (t.fetch.at - t.fetch.stall_cycles(), t.fetch.at, '-'),
                (t.fetch.at + 1, t.dispatch.at, 'b'),
                (t.dispatch.at + 1, t.issue.at, 'q'),
                (t.issue.at + 1, t.result_ready, '~'),
                (t.result_ready + 1, t.commit.at, 'r'),
            ];
            for (from, to, mark) in waiting_spans {
                for cycle in from..to {
                    row[cycle as usize] = mark;
                }
            }
            let step_marks = [
                (t.fetch.at, 'F'),
                (t.dispatch.at, 'D'),
                (t.issue.at, 'I'),
                (t.result_ready, 'X'),
                (t.commit.at, 'C'),
            ];
            for (at, mark) in step_marks {
                row[at as usize] = mark;
            }
            let mut line = format!("{n:>3}  {:<w$}", t.inst.to_string());
            for mark in row {
                write!(line, "{mark:>3}").unwrap();
            }
            writeln!(out, "{}", line.trim_end()).unwrap();
        }
        out.push_str(LEGEND);
        out
    }

    fn inst_column_width(&self) -> usize {
        self.insts.iter().map(|t| t.inst.to_string().len()).max().unwrap_or(0).max(11)
    }
}

fn describe(stalls: &[(Why, u64)]) -> String {
    let parts: Vec<String> =
        stalls.iter().map(|(why, cycles)| format!("{why} +{cycles}")).collect();
    parts.join(", ")
}

const LEGEND: &str = "\
F fetch   b in fetch buffer   D rename + dispatch   q in issue queue   I issue   ~ executing
X result ready   r waiting to commit   C commit   - stalled before fetch
";
