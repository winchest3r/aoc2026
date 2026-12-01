use crate::aoc2026::Solution;

pub struct FirstSolution;

impl Solution for FirstSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut count: [u32; 1000] = [0; 1000];
        for n in input.trim().lines().map(|l| l.parse::<usize>().unwrap()) {
            count[n] += 1;
        }
        let mut vals: [(usize, u32); 3] = [(0, 0); 3];
        for (i, &c) in count.iter().enumerate() {
            if c > vals[0].1 {
                vals[2] = vals[1];
                vals[1] = vals[0];
                vals[0] = (i, c);
            } else if c > vals[1].1 {
                vals[2] = vals[1];
                vals[1] = (i, c);
            } else if c > vals[2].1 {
                vals[2] = (i, c);
            }
        }
        vals.iter().map(|(v, _)| v).product::<usize>().to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let mut count: [u32; 1000] = [0; 1000];
        for n in input.trim().lines().map(|l| l.parse::<usize>().unwrap()) {
            count[n] += 1;
        }
        let mut vals: [(usize, u32); 3] = [(0, 9999); 3];
        for (i, &c) in count.iter().enumerate().filter(|(_, c)| **c != 0) {
            if c < vals[0].1 {
                vals[2] = vals[1];
                vals[1] = vals[0];
                vals[0] = (i, c);
            } else if c < vals[1].1 {
                vals[2] = vals[1];
                vals[1] = (i, c);
            } else if c < vals[2].1 {
                vals[2] = (i, c);
            }
        }
        vals.iter().map(|(v, _)| v).product::<usize>().to_string()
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
