use std::convert::identity;

use aoc::*;

fn solve(input: &str, fuel_consumption: fn(isize) -> isize) -> isize {
    let crabs: Vec<isize> = input
        .trim()
        .split(',')
        .map(|n| n.parse::<isize>().unwrap())
        .collect();

    let min = crabs.iter().min().unwrap();
    let max = crabs.iter().max().unwrap();

    (*min..*max)
        .map(|point| {
            crabs.iter().fold(0, |acc, crab| {
                let d = (*crab - point).abs();
                acc + fuel_consumption(d)
            })
        })
        .min()
        .unwrap()
}

#[part(1)]
fn part_one(input: &str) -> impl Display {
    solve(input, identity)
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    solve(input, |d| d * (d + 1) / 2)
}

#[test]
fn test() {
    let input = "16,1,2,0,4,2,7,1,2,14";
    assert_solution!(part_one, input, "37");
    assert_solution!(part_two, input, "168");
}
