use aoc::*;
use itertools::Itertools;

#[part(1)]
fn part_one(input: &str) -> impl Display {
    let input = input.replace("Time:", "").replace("Distance:", "");
    let times = input
        .lines().next()
        .unwrap()
        .split_ascii_whitespace()
        .map(|n| n.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let distances = input
        .lines()
        .nth(1)
        .unwrap()
        .split_ascii_whitespace()
        .map(|n| n.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    let races = times.into_iter().zip(distances).collect::<Vec<_>>();

    

    races
        .into_iter()
        .map(|(time, record)| {
            (0..=time)
                .filter(|hold| hold * (time - hold) > record)
                .count()
        })
        .reduce(|a, b| a * b)
        .unwrap()
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    let input = input.replace("Time:", "").replace("Distance:", "");
    let time = input
        .lines().next()
        .unwrap()
        .split_ascii_whitespace()
        .join("")
        .parse::<usize>()
        .unwrap();
    let distance = input
        .lines()
        .nth(1)
        .unwrap()
        .split_ascii_whitespace()
        .join("")
        .parse::<usize>()
        .unwrap();

    

    (0..=time)
        .filter(|hold| hold * (time - hold) > distance)
        .count()
}

#[test]
fn test() {
    let input = "Time:      7  15   30
Distance:  9  40  200";
    assert_solution!(part_one, input, "288");
    assert_solution!(part_two, input, "71503");
}
