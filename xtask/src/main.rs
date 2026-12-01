use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process,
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
    /// Run a day's solution in release mode and optionally submit the answer
    Solve {
        /// Defaults to the current year
        #[clap(short, long)]
        year: Option<u16>,
        /// Defaults to today during December
        #[clap(short, long)]
        day: Option<u8>,
        /// Runs every solved part when omitted. With --submit it defaults to
        /// the first part that has not been solved on adventofcode.com yet
        #[clap(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
        part: Option<u8>,
        /// Submit the answer to adventofcode.com
        #[clap(short, long)]
        submit: bool,
    },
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
        Command::Solve {
            year,
            day,
            part,
            submit,
        } => {
            let (year, day) = default_date(year, day)?;
            validate(year, day)?;
            if !is_unlocked(year, day)? {
                return Err(format!("{year} day {day} is not unlocked yet").into());
            }
            if !input_path(&root, year, day).exists() {
                fetch(&root, year, day)?;
            }
            if submit {
                solve_and_submit(&root, year, day, part)?;
            } else {
                solve(&root, year, day, part)?;
            }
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

fn input_path(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join(format!("inputs/{year}/{day:02}.txt"))
}

fn fetch(root: &Path, year: u16, day: u8) -> Result<()> {
    let path = input_path(root, year, day);
    if path.exists() {
        println!("inputs/{year}/{day:02}.txt already exists, not downloading again");
        return Ok(());
    }

    let input = get(&format!("https://adventofcode.com/{year}/day/{day}/input"))?;

    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, input)?;
    println!("Downloaded inputs/{year}/{day:02}.txt");
    Ok(())
}

/// Same defaults as the solutions binary: the current year, and today's day
/// during December. Puzzles unlock at midnight US Eastern time.
fn default_date(year: Option<u16>, day: Option<u8>) -> Result<(u16, u8)> {
    if let (Some(year), Some(day)) = (year, day) {
        return Ok((year, day));
    }

    let today = Timestamp::now()
        .to_zoned_datetime(tz::TimeZone::fixed(tz::offset(-5)))
        .date();
    let year = year.unwrap_or(u16::try_from(today.year())?);
    let day = match day {
        Some(day) => day,
        None if today.month() == 12 && today.day() <= 25 => u8::try_from(today.day())?,
        None => return Err("no puzzle today, pass the day with -d".into()),
    };
    eprintln!("{year} day {day}");
    Ok((year, day))
}

/// Runs the solutions binary with its output going straight to the terminal.
fn solve(root: &Path, year: u16, day: u8, part: Option<u8>) -> Result<()> {
    let mut cmd = solutions_command(root, year, day);
    if let Some(part) = part {
        cmd.args(["-p", &part.to_string()]);
    }
    if !cmd.status()?.success() {
        return Err("running the solution failed".into());
    }
    Ok(())
}

fn solve_and_submit(root: &Path, year: u16, day: u8, part: Option<u8>) -> Result<()> {
    let accepted = accepted_answers(&get(&format!("https://adventofcode.com/{year}/day/{day}"))?);

    let part = match part {
        Some(part) => part,
        None if accepted.len() < 2 => accepted.len() as u8 + 1,
        None => return Err(format!("both parts of {year} day {day} are already solved").into()),
    };

    let output = solutions_command(root, year, day)
        .args(["-p", &part.to_string()])
        .stderr(process::Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("running the solution failed".into());
    }
    let answer = String::from_utf8(output.stdout)?.trim().to_string();
    println!("Part {part}: {answer}");

    if let Some(expected) = accepted.get(usize::from(part) - 1) {
        if *expected == answer {
            println!("Part {part} is already solved and the answer matches");
            return Ok(());
        }
        return Err(
            format!("part {part} is already solved with a different answer: {expected}").into(),
        );
    }
    if part == 2 && accepted.is_empty() {
        return Err("part 1 has to be solved before part 2".into());
    }
    if answer.is_empty() || answer.contains('\n') {
        return Err("refusing to submit an empty or multi-line answer".into());
    }

    let response = post_form(
        &format!("https://adventofcode.com/{year}/day/{day}/answer"),
        &[("level", &part.to_string()), ("answer", &answer)],
    )?;
    let message = article_text(&response)
        .ok_or("could not find the result in the response from adventofcode.com")?;

    if message.starts_with("That's the right answer") {
        println!("{message}");
        Ok(())
    } else {
        Err(message.into())
    }
}

/// `cargo run` for the solutions binary in release mode, with stdout captured
/// or inherited depending on how the command is run.
fn solutions_command(root: &Path, year: u16, day: u8) -> process::Command {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut cmd = process::Command::new(cargo);
    cmd.current_dir(root).args([
        "run",
        "-q",
        "--release",
        "-p",
        "solutions",
        "--",
        "-y",
        &year.to_string(),
        "-d",
        &day.to_string(),
    ]);
    cmd
}

/// The answers adventofcode.com already accepted, in part order. The puzzle
/// page shows each one as `Your puzzle answer was <code>...</code>`.
fn accepted_answers(page: &str) -> Vec<String> {
    const PREFIX: &str = "Your puzzle answer was <code>";
    page.match_indices(PREFIX)
        .filter_map(|(i, _)| {
            let rest = &page[i + PREFIX.len()..];
            rest.find("</code>")
                .map(|end| decode_entities(&rest[..end]))
        })
        .collect()
}

/// The text of the `<article>` that holds the result of a submission, with the
/// tags removed and whitespace collapsed.
fn article_text(html: &str) -> Option<String> {
    let start = html.find("<article")?;
    let start = start + html[start..].find('>')? + 1;
    let end = start + html[start..].find("</article>")?;

    let mut text = String::new();
    let mut in_tag = false;
    for c in html[start..end].chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = decode_entities(&text);
    Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn decode_entities(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn get(url: &str) -> Result<String> {
    let (cookie, user_agent) = credentials()?;
    let response = ureq::get(url)
        .header("Cookie", cookie)
        .header("User-Agent", user_agent)
        .call();
    read_response(url, response)
}

fn post_form(url: &str, form: &[(&str, &str)]) -> Result<String> {
    let (cookie, user_agent) = credentials()?;
    let response = ureq::post(url)
        .header("Cookie", cookie)
        .header("User-Agent", user_agent)
        .send_form(form.iter().copied());
    read_response(url, response)
}

fn read_response(
    url: &str,
    response: std::result::Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<String> {
    match response {
        Ok(mut res) => Ok(res.body_mut().read_to_string()?),
        Err(ureq::Error::StatusCode(400)) => {
            Err("server rejected the request, AOC_SESSION is probably expired".into())
        }
        Err(ureq::Error::StatusCode(404)) => Err(format!("{url} was not found").into()),
        Err(e) => Err(format!("request to {url} failed: {e}").into()),
    }
}

/// The `Cookie` and `User-Agent` headers for requests to adventofcode.com.
fn credentials() -> Result<(String, String)> {
    let session = required_var(
        "AOC_SESSION",
        "the value of the `session` cookie from adventofcode.com",
    )?;
    let user_agent = required_var(
        "AOC_USER_AGENT",
        "contact info for the AoC maintainers, e.g. `github.com/you/repo by you@example.com`",
    )?;
    Ok((format!("session={session}"), user_agent))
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
    fn finds_accepted_answers() {
        let page = r#"<article class="day-desc">...</article>
<p>Your puzzle answer was <code>1234</code>.</p>
<article class="day-desc">...</article>
<p>Your puzzle answer was <code>a&amp;b</code>.</p>"#;
        assert_eq!(accepted_answers(page), ["1234", "a&b"]);
        assert!(accepted_answers("<p>To begin, get your puzzle input.</p>").is_empty());
    }

    #[test]
    fn extracts_submission_result() {
        let html = r#"<main>
<article><p>That&#39;s not the right answer; your answer is too low.  If you&#39;re stuck,
make sure you&#39;re using the full input data. <a href="/2023/day/1">[Return to Day 1]</a></p></article>
</main>"#;
        assert_eq!(
            article_text(html).unwrap(),
            "That's not the right answer; your answer is too low. If you're stuck, \
             make sure you're using the full input data. [Return to Day 1]"
        );
        assert_eq!(article_text("<main></main>"), None);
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
