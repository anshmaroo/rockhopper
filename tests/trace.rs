use rockhopper::{CoreConfig, Reg, Run, Unit, Why, parse_program, simulate};

const TRACE: &str = include_str!("../programs/trace.txt");

fn run(cfg: &CoreConfig) -> Run {
    simulate(cfg, parse_program(TRACE).unwrap()).unwrap()
}

#[test]
fn matches_the_worked_trace() {
    let run = run(&CoreConfig::toy());
    let times: Vec<[u64; 5]> = (run.insts.iter())
        .map(|t| [t.fetch.at, t.dispatch.at, t.issue.at, t.result_ready, t.commit.at])
        .collect();
    #[rustfmt::skip]
    let expected = [
        //  F   D   I   X   C
        [   0,  1,  2, 12, 13],
        [   1,  2, 12, 13, 14],
        [   2,  3,  4,  5, 15],
        [   3,  4,  5,  6, 16],
        [   4, 13, 14, 15, 17],
        [   5, 14, 15, 16, 18],
        [  13, 15, 16, 17, 19],
    ];
    assert_eq!(times, expected);

    assert_eq!(run.insts[1].issue.why, Why::Operand(Reg(1)));
    assert_eq!(run.insts[2].commit.why, Why::InOrderCommit);
    assert_eq!(run.insts[4].dispatch.why, Why::RobFull);
    assert_eq!(run.insts[6].fetch.why, Why::FetchBufferFull);
}

#[test]
fn in_order_issue_holds_back_independent_work() {
    let mut cfg = CoreConfig::toy();
    cfg.in_order_issue = true;
    let issue = &run(&cfg).insts[2].issue;
    assert_eq!(issue.at, 13);
    assert_eq!(issue.stalls, [(Why::InOrderIssue, 8), (Why::UnitBusy(Unit::Alu), 1)]);
}

#[test]
fn a_small_free_list_stalls_dispatch() {
    let mut cfg = CoreConfig::toy();
    cfg.rob_entries = 16;
    cfg.phys_regs = cfg.arch_regs + 2;
    let dispatch = &run(&cfg).insts[2].dispatch;
    assert_eq!(dispatch.at, 13);
    assert_eq!(dispatch.why, Why::NoFreeRegister);
}

#[test]
fn bad_input_is_an_error_not_a_panic() {
    let cfg = CoreConfig::toy();
    assert!(parse_program("frob r1, r2").is_err());
    assert!(simulate(&cfg, parse_program("add r99, r1").unwrap()).is_err());
    assert!(parse_program("add r1, x2").is_err());
    let mut bad = CoreConfig::toy();
    bad.rob_entries = 0;
    assert!(simulate(&bad, parse_program(TRACE).unwrap()).is_err());
}
