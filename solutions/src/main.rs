mod year_2021;
mod year_2022;
mod year_2023;
mod year_2026;

mod util;

use aoc::*;
use clap::Parser;
use jiff::{
    Timestamp,
    tz::{self, TimeZone},
};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::exit,
    time::Instant,
};

#[derive(Debug, Parser)]
#[clap(author = "Luka Dornhecker")]
struct Opts {
    /// Defaults to the current year
    #[clap(short, long)]
    year: Option<u16>,
    /// Defaults to today during December
    #[clap(short, long)]
    day: Option<u8>,
    /// Runs every solved part when omitted
    #[clap(short, long)]
    part: Option<Part>,
    #[clap(short, long)]
    bench: bool,
    /// Input file, or `-` for stdin. Defaults to inputs/YEAR/DAY.txt
    input: Option<PathBuf>,
}

fn main() {
    let opts = Opts::parse();

    let today = Timestamp::now()
        .to_zoned_datetime(TimeZone::fixed(tz::offset(-5)))
        .date();
    let year = opts.year.unwrap_or(today.year() as u16);
    let day = opts.day.unwrap_or_else(|| {
        if today.month() == 12 && today.day() <= 25 {
            today.day() as u8
        } else {
            fail("No puzzle today, pass the day with -d")
        }
    });

    if opts.year.is_none() || opts.day.is_none() {
        eprintln!("{year} day {day}");
    }

    let solvers: Vec<&Solver> = match opts.part {
        Some(part) => match aoc::find(year, day, part) {
            Some(solver) => vec![solver],
            None => fail(&format!("No solution for {year} day {day} part {part}")),
        },
        None => [Part::One, Part::Two]
            .into_iter()
            .filter_map(|part| aoc::find(year, day, part))
            .collect(),
    };
    if solvers.is_empty() {
        fail(&format!("No solution for {year} day {day}"));
    }

    let input = read_input(opts.input, year, day);

    for solver in solvers {
        let start = Instant::now();
        let output = (solver.solve)(&input);
        let took = start.elapsed();

        if opts.part.is_some() {
            println!("{output}");
        } else if output.contains('\n') {
            println!("Part {}:\n{output}", solver.part);
        } else {
            println!("Part {}: {output}", solver.part);
        }

        if opts.bench {
            eprintln!("Took {took:?}");
        }
    }
}

fn read_input(path: Option<PathBuf>, year: u16, day: u8) -> String {
    let path = path.unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("solutions lives inside the workspace")
            .join("inputs")
            .join(year.to_string())
            .join(format!("{day:02}.txt"))
    });

    if path == Path::new("-") {
        let mut input = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut input) {
            fail(&format!("Could not read stdin: {e}"));
        }
        return input;
    }

    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        let hint = if path.exists() {
            String::new()
        } else {
            format!("\nRun `cargo aoc fetch {year} {day}` to download it")
        };
        fail(&format!("Could not read {}: {e}{hint}", path.display()))
    })
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    exit(1);
}

#[test]
fn solvers_are_unique() {
    let mut seen = std::collections::HashSet::new();
    for s in aoc::solvers() {
        assert!(
            seen.insert((s.year, s.day, s.part as u8)),
            "{} registers part {} more than once",
            s.module,
            s.part
        );
    }
}
