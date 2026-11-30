use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use clap::{Parser, Subcommand};
use jiff::{Timestamp, civil::Date, tz};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Parser)]
#[clap(about = "Advent of Code helper tasks")]
struct Opts {
    #[clap(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create the solution file for a day and download its input
    New { year: u16, day: u8 },
    /// Download the input for a day
    Fetch { year: u16, day: u8 },
}

const TEMPLATE: &str = r#"use aoc::*;

#[part(1)]
fn part_one(input: &str) -> impl Display {
    input.lines().count()
}

#[test]
fn test() {
    let input = "";
    assert_solution!(part_one, input, "0");
}
"#;

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let opts = Opts::parse();
    let root = workspace_root();

    match dotenvy::from_path(root.join(".env")) {
        Ok(()) => {}
        Err(e) if e.not_found() => {}
        Err(e) => return Err(format!("could not read .env: {e}").into()),
    }

    match opts.command {
        Command::New { year, day } => {
            validate(year, day)?;
            scaffold(&root, year, day)?;
            if is_unlocked(year, day)? {
                fetch(&root, year, day)?;
            } else {
                println!("Puzzle is not unlocked yet, run `cargo aoc fetch {year} {day}` later");
            }
        }
        Command::Fetch { year, day } => {
            validate(year, day)?;
            if !is_unlocked(year, day)? {
                return Err(format!("{year} day {day} is not unlocked yet").into());
            }
            fetch(&root, year, day)?;
        }
    }

    Ok(())
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives inside the workspace")
        .to_path_buf()
}

fn validate(year: u16, day: u8) -> Result<()> {
    if year < 2015 {
        return Err(format!("Advent of Code started in 2015, got {year}").into());
    }
    if !(1..=25).contains(&day) {
        return Err(format!("day must be between 1 and 25, got {day}").into());
    }
    Ok(())
}

fn scaffold(root: &Path, year: u16, day: u8) -> Result<()> {
    let src = root.join("solutions/src");
    let year_dir = src.join(format!("year_{year}"));

    if !year_dir.exists() {
        fs::create_dir_all(&year_dir)?;
        fs::write(
            year_dir.join("mod.rs"),
            format!("automod::dir!(pub \"src/year_{year}\");\n"),
        )?;
        add_year_module(&src.join("main.rs"), year)?;
        println!("Created solutions/src/year_{year}/mod.rs");
    }

    let day_file = year_dir.join(format!("day{day:02}.rs"));
    if day_file.exists() {
        println!("solutions/src/year_{year}/day{day:02}.rs already exists, leaving it alone");
    } else {
        fs::write(&day_file, TEMPLATE)?;
        println!("Created solutions/src/year_{year}/day{day:02}.rs");
    }

    Ok(())
}

/// Adds `mod year_XXXX;` to main.rs, keeping the year modules sorted.
fn add_year_module(main_rs: &Path, year: u16) -> Result<()> {
    let source = fs::read_to_string(main_rs)?;
    let new_line = format!("mod year_{year};");

    let mut lines: Vec<&str> = source.lines().collect();
    let year_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with("mod year_"))
        .map(|(i, _)| i)
        .collect();

    let insert_at = year_lines
        .iter()
        .find(|&&i| lines[i] > new_line.as_str())
        .copied()
        .or_else(|| year_lines.last().map(|i| i + 1))
        .unwrap_or(0);
    lines.insert(insert_at, &new_line);

    fs::write(main_rs, lines.join("\n") + "\n")?;
    Ok(())
}

fn fetch(root: &Path, year: u16, day: u8) -> Result<()> {
    let path = root.join(format!("inputs/{year}/{day:02}.txt"));
    if path.exists() {
        println!("inputs/{year}/{day:02}.txt already exists, not downloading again");
        return Ok(());
    }

    let session = required_var(
        "AOC_SESSION",
        "the value of the `session` cookie from adventofcode.com",
    )?;
    let user_agent = required_var(
        "AOC_USER_AGENT",
        "contact info for the AoC maintainers, e.g. `github.com/you/repo by you@example.com`",
    )?;

    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let response = ureq::get(&url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", user_agent)
        .call();

    let input = match response {
        Ok(mut res) => res.body_mut().read_to_string()?,
        Err(ureq::Error::StatusCode(400)) => {
            return Err("server rejected the request, AOC_SESSION is probably expired".into());
        }
        Err(ureq::Error::StatusCode(404)) => {
            return Err(format!("no input found for {year} day {day}").into());
        }
        Err(e) => return Err(format!("downloading {url} failed: {e}").into()),
    };

    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, input)?;
    println!("Downloaded inputs/{year}/{day:02}.txt");
    Ok(())
}

fn required_var(name: &str, description: &str) -> Result<String> {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => Ok(v.trim().to_string()),
        _ => Err(format!(
            "{name} is not set. Set it in the environment or in .env to {description}"
        )
        .into()),
    }
}

fn unlock_time(year: u16, day: u8) -> Result<Timestamp> {
    let midnight = Date::new(i16::try_from(year)?, 12, i8::try_from(day)?)?.at(0, 0, 0, 0);
    Ok(tz::offset(-5).to_timestamp(midnight)?)
}

fn is_unlocked(year: u16, day: u8) -> Result<bool> {
    Ok(Timestamp::now() >= unlock_time(year, day)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_time_is_midnight_eastern() {
        assert_eq!(
            unlock_time(2023, 1).unwrap(),
            "2023-12-01T05:00:00Z".parse::<Timestamp>().unwrap()
        );
    }

    #[test]
    fn adds_year_module_in_order() {
        let dir = std::env::temp_dir().join(format!("xtask-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let main_rs = dir.join("main.rs");

        fs::write(&main_rs, "mod year_2021;\nmod year_2023;\n\nmod util;\n").unwrap();
        add_year_module(&main_rs, 2022).unwrap();
        add_year_module(&main_rs, 2024).unwrap();

        assert_eq!(
            fs::read_to_string(&main_rs).unwrap(),
            "mod year_2021;\nmod year_2022;\nmod year_2023;\nmod year_2024;\n\nmod util;\n"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
