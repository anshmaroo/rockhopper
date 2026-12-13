// cargo run --example sweep

use rockhopper::{CoreConfig, parse_program, simulate};

fn main() {
    let mut program_text = String::new();
    for _ in 0..50 {
        program_text.push_str("div r1, r2\n");
        for r in 3..9 {
            program_text.push_str(&format!("add r{r}, r{}\n", r + 10));
        }
    }
    let program = parse_program(&program_text).unwrap();

    let rob_sizes = [4, 8, 16, 32, 64];
    println!("cycles for {} instructions", program.len());
    print!("{:>12}", "ROB entries");
    for rob in rob_sizes {
        print!("{rob:>7}");
    }
    println!();
    for dividers in [1, 2] {
        print!("{:>12}", format!("{dividers} divider(s)"));
        for rob in rob_sizes {
            let mut cfg = CoreConfig::toy();
            cfg.rob_entries = rob;
            cfg.iq_entries = rob;
            cfg.unit_copies.mdu = dividers;
            let run = simulate(&cfg, program.clone()).unwrap();
            print!("{:>7}", run.cycles());
        }
        println!();
    }
}
