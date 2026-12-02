use aoc::*;

const WAYPOINTS: &[u8; 6] = b"roygbv";

fn index(c: u8) -> usize {
    WAYPOINTS.iter().position(|&w| w == c).unwrap()
}

fn steps(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

#[part(1)]
fn part_one(input: &str) -> impl Display {
    input
        .trim()
        .bytes()
        .map(index)
        .fold((0, 0), |(pos, total), next| {
            (next, total + steps(pos, next))
        })
        .1
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    let mut counts = [0; 6];
    for c in input.trim().bytes() {
        counts[index(c)] += 1;
    }

    let (mut pos, mut total) = (0, 0);

    while let Some(next) = (0..6)
        .filter(|&c| counts[c] > 0)
        .max_by_key(|&c| steps(pos, c))
    {
        counts[next] -= 1;
        total += steps(pos, next);
        pos = next;
    }

    total
}

#[test]
fn test() {
    assert_solution!(part_one, "roygbv", 11);
    assert_solution!(part_one, "vbgyor", 30);
    assert_solution!(part_one, "vvvvvv", 35);
    assert_solution!(part_two, "vrvbvg", 33);
}
