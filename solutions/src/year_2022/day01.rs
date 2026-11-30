use std::cmp::Reverse;

use aoc::*;

#[part(1)]
fn part_one(input: &str) -> impl Display {
    let sums = sum_calories(input);
    sums.first().unwrap().to_owned()
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    let sums = sum_calories(input);
    sums.iter().take(3).sum::<usize>()
}

fn sum_calories(input: &str) -> Vec<usize> {
    let lines = input.lines().collect::<Vec<&str>>();
    let mut sums = lines
        .split(|line| line.is_empty())
        .map(|group| {
            group
                .iter()
                .map(|line| line.parse::<usize>().unwrap())
                .sum::<usize>()
        })
        .collect::<Vec<_>>();
    sums.sort_by_key(|&x| Reverse(x));
    sums
}

#[test]
fn test() {
    let input = "1000
2000
3000

4000

5000
6000

7000
8000
9000

10000";
    assert_solution!(part_one, input, "24000");
    assert_solution!(part_two, input, "45000");
}
