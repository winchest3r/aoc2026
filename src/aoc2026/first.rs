use std::collections::HashMap;

use crate::aoc2026::Solution;

pub struct FirstSolution;

impl Solution for FirstSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut count: HashMap<u64, u64> = HashMap::new();

        for n in input
            .trim()
            .lines()
            .map(|l| l.trim().parse::<u64>().unwrap())
        {
            *count.entry(n).or_default() += 1;
        }

        let result: u64 = {
            let mut counts: Vec<_> = count.into_iter().collect();
            counts.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
            counts.iter().take(3).map(|(n, _)| n).product()
        };

        result.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let mut count: HashMap<u64, u64> = HashMap::new();

        for n in input
            .trim()
            .lines()
            .map(|l| l.trim().parse::<u64>().unwrap())
        {
            *count.entry(n).or_default() += 1;
        }

        let result: u64 = {
            let mut counts: Vec<_> = count.into_iter().collect();
            counts.sort_by_key(|(_, v)| *v);
            counts.iter().take(3).map(|(n, _)| n).product()
        };

        result.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"57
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
76
";

    #[test]
    fn day01_part1() {
        let actual = FirstSolution::part1(INPUT);
        assert_eq!(actual, "186276");
    }

    #[test]
    fn day01_part2() {
        let actual = FirstSolution::part2(INPUT);
        assert_eq!(actual, "193050");
    }
}
