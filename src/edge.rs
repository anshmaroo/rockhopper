use std::fmt;

use crate::config::Unit;
use crate::isa::Reg;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

// https://ieeexplore.ieee.org/stamp/stamp.jsp?tp=&arnumber=937434
// ^ this basically sums up this entire file + methodology. 
// dependency graph in program order -> attribute stalls to pretty much any microarchitectural feature

pub enum Why {
    NoStall,
    FetchBufferFull,
    RobFull,
    IqFull,
    NoFreeRegister,
    InOrderDispatch,
    Operand(Reg),
    InOrderIssue,
    UnitBusy(Unit),
    InOrderCommit,
}

impl Why {
    pub fn label(self) -> &'static str {
        match self {
            Why::NoStall => "no stall",
            Why::FetchBufferFull => "fetch buffer full",
            Why::RobFull => "ROB full",
            Why::IqFull => "IQ full",
            Why::NoFreeRegister => "no free register",
            Why::InOrderDispatch => "in-order dispatch",
            Why::Operand(_) => "operands",
            Why::InOrderIssue => "in-order issue",
            Why::UnitBusy(_) => "unit busy",
            Why::InOrderCommit => "in-order commit",
        }
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Operand(reg) => write!(f, "{reg}"),
            Why::UnitBusy(unit) => write!(f, "{unit} busy"),
            other => f.write_str(other.label()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub at: u64,
    pub why: Why,
}

impl Edge {
    pub fn new(at: u64, why: Why) -> Self {
        Self { at, why }
    }
}

#[derive(Clone, Debug)]
pub struct Step {
    pub at: u64,
    pub why: Why,
    pub stalls: Vec<(Why, u64)>,
}

impl Step {
    pub fn stall_cycles(&self) -> u64 {
        self.stalls.iter().map(|&(_, cycles)| cycles).sum()
    }
}


// instruction can step at its latest edge. earliest edge represents time if there are zero stalls
pub fn latest(edges: impl IntoIterator<Item = Edge>) -> Step {
    let mut edges: Vec<Edge> = edges.into_iter().collect();
    let no_stall = edges[0];
    edges.sort_by_key(|edge| edge.at); // stable, so a tie goes to the edge listed first
    let mut step = Step { at: no_stall.at, why: no_stall.why, stalls: Vec::new() };
    for edge in edges {
        if edge.at > step.at {
            step.stalls.push((edge.why, edge.at - step.at));
            step.at = edge.at;
            step.why = edge.why;
        }
    }
    step
}
