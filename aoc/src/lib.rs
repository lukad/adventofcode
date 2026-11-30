use std::str::FromStr;

pub use aoc_derive::part;
pub use std::fmt::Display;

#[doc(hidden)]
pub use inventory;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Part {
    One,
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::One => f.write_str("1"),
            Self::Two => f.write_str("2"),
        }
    }
}

impl FromStr for Part {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "1" | "one" => Ok(Self::One),
            "2" | "two" => Ok(Self::Two),
            _ => Err(format!("Unknown part {}", s)),
        }
    }
}

/// A single registered part of a puzzle. Created by `#[part(N)]`.
#[derive(Debug)]
pub struct Solver {
    pub year: u16,
    pub day: u8,
    pub part: Part,
    pub module: &'static str,
    pub solve: fn(&str) -> String,
}

inventory::collect!(Solver);

/// All solvers registered with `#[part(N)]` anywhere in the binary.
pub fn solvers() -> impl Iterator<Item = &'static Solver> {
    inventory::iter::<Solver>.into_iter()
}

pub fn find(year: u16, day: u8, part: Part) -> Option<&'static Solver> {
    solvers().find(|s| s.year == year && s.day == day && s.part == part)
}

#[macro_export]
macro_rules! assert_solution(
    ($part:ident, $input:expr, $expected:expr) => {
        assert_eq!($part($input).to_string(), $expected.to_string());
    }
);

#[doc(hidden)]
pub mod __private {
    pub const fn year_from_module_path(path: &str) -> u16 {
        match number_after_segment_prefix(path.as_bytes(), b"year_") {
            Some(n) if n <= u16::MAX as u32 => n as u16,
            _ => panic!("#[part] must be used in a module named like `year_2023::day01`"),
        }
    }

    pub const fn day_from_module_path(path: &str) -> u8 {
        match number_after_segment_prefix(path.as_bytes(), b"day") {
            Some(n) if n >= 1 && n <= 25 => n as u8,
            _ => panic!("#[part] must be used in a module named like `year_2023::day01`"),
        }
    }

    const fn number_after_segment_prefix(path: &[u8], prefix: &[u8]) -> Option<u32> {
        let mut start = 0;

        while start < path.len() {
            let mut end = start;
            while end < path.len() && path[end] != b':' {
                end += 1;
            }

            if let Some(n) = parse_segment(path, start, end, prefix) {
                return Some(n);
            }

            start = end;
            while start < path.len() && path[start] == b':' {
                start += 1;
            }
        }
        None
    }

    const fn parse_segment(path: &[u8], start: usize, end: usize, prefix: &[u8]) -> Option<u32> {
        let digits_start = start + prefix.len();
        if digits_start >= end {
            return None;
        }

        let mut i = 0;
        while i < prefix.len() {
            if path[start + i] != prefix[i] {
                return None;
            }
            i += 1;
        }

        let mut n: u32 = 0;
        let mut i = digits_start;
        while i < end {
            let c = path[i];
            if !c.is_ascii_digit() || n > 100_000 {
                return None;
            }
            n = n * 10 + (c - b'0') as u32;
            i += 1;
        }
        Some(n)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_module_path() {
            assert_eq!(year_from_module_path("solutions::year_2023::day12"), 2023);
            assert_eq!(day_from_module_path("solutions::year_2023::day12"), 12);
            assert_eq!(
                day_from_module_path("solutions::year_2023::day01::inner"),
                1
            );
            assert_eq!(
                number_after_segment_prefix(b"solutions::daily::day7", b"day"),
                Some(7)
            );
            assert_eq!(number_after_segment_prefix(b"solutions::day", b"day"), None);
        }
    }
}
