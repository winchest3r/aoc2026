use crate::aoc2026::Solution;

pub struct FirstSolution;

impl Solution for FirstSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        input.trim().to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        input.trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"example
";

    #[test]
    fn day01_part1() {
        let actual = FirstSolution::part1(INPUT);
        assert_eq!(actual, "example");
    }

    #[test]
    fn day01_part2() {
        let actual = FirstSolution::part2(INPUT);
        assert_eq!(actual, "example");
    }
}
