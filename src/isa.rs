use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opcode {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Reg(pub usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inst {
    pub op: Opcode,
    pub dst: Option<Reg>,
    pub srcs: Vec<Reg>,
}

impl Opcode {
    pub const ALL: [Opcode; 4] = [Opcode::Add, Opcode::Sub, Opcode::Mul, Opcode::Div];

    pub fn name(self) -> &'static str {
        match self {
            Opcode::Add => "add",
            Opcode::Sub => "sub",
            Opcode::Mul => "mul",
            Opcode::Div => "div",
        }
    }
}

impl Inst {
    // "add r4, r3, r3": the first register is the destination, the rest are sources
    pub fn parse(text: &str) -> Result<Inst, String> {
        let text = text.trim();
        let (op_name, operands) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let op: Opcode = op_name.parse()?;
        let mut regs: Vec<Reg> = Vec::new();
        for operand in operands.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            regs.push(operand.parse()?);
        }
        let srcs = regs.iter().skip(1).copied().collect();
        Ok(Inst { op, dst: regs.first().copied(), srcs })
    }
}

pub fn parse_program(text: &str) -> Result<Vec<Inst>, String> {
    let mut program = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.split('#').next().unwrap_or("").trim();
        if !code.is_empty() {
            program.push(Inst::parse(code).map_err(|e| format!("line {}: {e}", i + 1))?);
        }
    }
    Ok(program)
}

impl FromStr for Opcode {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        let known = Opcode::ALL.into_iter().find(|op| op.name() == name);
        known.ok_or_else(|| format!("unknown opcode `{name}`"))
    }
}

impl FromStr for Reg {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let number = text.strip_prefix('r').and_then(|n| n.parse().ok());
        number.map(Reg).ok_or_else(|| format!("`{text}` isn't a register"))
    }
}

impl fmt::Display for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

impl fmt::Display for Inst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let regs: Vec<String> = self.dst.iter().chain(&self.srcs).map(Reg::to_string).collect();
        if regs.is_empty() {
            write!(f, "{}", self.op)
        } else {
            write!(f, "{} {}", self.op, regs.join(", "))
        }
    }
}
