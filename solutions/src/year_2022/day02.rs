use aoc::*;

pub trait SignedModulo {
    fn modulo(&self, n: Self) -> Self;
}

macro_rules! impl_signed_modulo {
    ($($t:ty)*) => ($(
      impl SignedModulo for $t {
        fn modulo(&self, n: Self) -> Self {
          let r = self % n;
          if r < 0 {
            r + n
          } else {
            r
          }
        }
      }
    )*)
}

impl_signed_modulo! { i8 i16 i32 i64 }

#[part(1)]
fn part_one(input: &str) -> impl Display {
    input.chars().collect::<Vec<_>>()[..]
        .chunks(4)
        .map(|x| (x[0] as i32 & 3, x[2] as i32 & 3))
        .map(|(a, b)| b + 1 + (b - a + 2).modulo(3) * 3)
        .sum::<i32>()
}

#[part(2)]
fn part_two(input: &str) -> impl Display {
    input.chars().collect::<Vec<_>>()[..]
        .chunks(4)
        .map(|x| (x[0] as i32 & 3, x[2] as i32 & 3))
        .map(|(a, b)| 1 + 3 * b + (a + b - 2).modulo(3))
        .sum::<i32>()
}

#[test]
fn test() {
    let input = "A Y
B X
C Z
";
    assert_solution!(part_one, input, "15");
    assert_solution!(part_two, input, "12");
}
