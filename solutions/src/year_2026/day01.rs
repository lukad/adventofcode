use std::cmp::Reverse;

use aoc::*;
use itertools::Itertools;

pub fn parse(input: &str, delim: &str) -> Vec<i64> {
    input
        .trim()
        .split(delim)
        .map(|line| line.parse().unwrap())
        .collect()
}

#[part(1)]
fn part_one(input: &str) -> impl Display {
    let ids: Vec<i64> = parse(input, "\n");
    ids.into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_id, count)| Reverse(*count))
        .take(3)
        .map(|(id, _count)| id)
        .product::<i64>()
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    let ids: Vec<i64> = parse(input, "\n");
    ids.into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_id, count)| *count)
        .take(3)
        .map(|(id, _count)| id)
        .product::<i64>()
}

#[test]
fn test() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_solution!(part_one, input, 186276);
    assert_solution!(part_two, input, 193050);
}
