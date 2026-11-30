mod year_2021;
mod year_2022;
mod year_2023;

mod util;

use aoc::*;
use clap::Parser;
use std::{io::Read, path::PathBuf, process::exit, str::FromStr, time::Instant};

#[derive(Debug, Parser)]
#[clap(author = "Luka Dornhecker")]
struct Opts {
    #[clap(short, long)]
    year: u16,
    #[clap(short, long)]
    day: u8,
    #[clap(short, long)]
    part: Part,
    #[clap(short, long)]
    bench: bool,
    input: PathBuf,
}

fn main() {
    let opts = Opts::parse();

    let Some(solver) = aoc::find(opts.year, opts.day, opts.part) else {
        eprintln!(
            "No solution for {} day {} part {:?}",
            opts.year, opts.day, opts.part
        );
        exit(1);
    };

    let mut input = String::new();
    if opts.input == PathBuf::from_str("-").unwrap() {
        std::io::stdin().read_to_string(&mut input).unwrap();
    } else {
        input = std::fs::read_to_string(opts.input).unwrap();
    }

    let start = Instant::now();
    let output = (solver.solve)(&input);
    let took = Instant::now().duration_since(start);

    println!("{}", output);

    if opts.bench {
        eprintln!("Took {:?}", took);
    }
}

#[test]
fn solvers_are_unique() {
    let mut seen = std::collections::HashSet::new();
    for s in aoc::solvers() {
        assert!(
            seen.insert((s.year, s.day, s.part as u8)),
            "{} registers part {:?} more than once",
            s.module,
            s.part
        );
    }
}
