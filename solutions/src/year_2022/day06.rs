use aoc::*;
use itertools::Itertools;

#[part(1)]
fn part_one(input: &str) -> impl Display {
    let chars = input.chars().collect::<Vec<_>>();
    
    solve(&chars, 4)
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    let chars = input.chars().collect::<Vec<_>>();
    
    solve(&chars, 14)
}

fn solve(chars: &[char], window_size: usize) -> usize {
    for i in 0..chars.len() - 4 {
        if chars[i..i + window_size].iter().all_unique() {
            return i + window_size;
        }
    }
    0
}

#[test]
fn test() {
    let input = "mjqjpqmgbljsphdztnvjfqwrcgsmlb";
    assert_solution!(part_one, input, "7");
    assert_solution!(part_two, input, "19");
}
