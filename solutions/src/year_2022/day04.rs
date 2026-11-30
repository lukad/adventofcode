use aoc::*;
use nom::{
    IResult, Parser,
    character::{complete::multispace1, streaming::char},
    combinator::{iterator, map},
    sequence::{separated_pair, terminated},
};

#[part(1)]
fn part_one(input: &str) -> impl Display {
    
    iterator(input, terminated(pair, multispace1))
        .filter(|[a, b, c, d]| (a >= c && b <= d) || (c >= a && d <= b))
        .count()
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    
    iterator(input, terminated(pair, multispace1))
        .filter(|[a, b, c, d]| a <= d && b >= c)
        .count()
}

fn pair(i: &str) -> IResult<&str, [i32; 4]> {
    map(
        separated_pair(range, char(','), range),
        |((a, b), (c, d))| [a, b, c, d],
    )
    .parse(i)
}

fn range(i: &str) -> IResult<&str, (i32, i32)> {
    separated_pair(
        nom::character::complete::i32,
        char('-'),
        nom::character::complete::i32,
    )
    .parse(i)
}

#[test]
fn test() {
    let input = "2-4,6-8
2-3,4-5
5-7,7-9
2-8,3-7
6-6,4-6
2-6,4-8
";
    assert_solution!(part_one, input, "2");
    assert_solution!(part_two, input, "4");
}
