use crate::aoc2026::Solution;

pub struct SecondSolution;

impl Solution for SecondSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        // travel in cycle in loop while input instructions not parsed.
        let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
        let mut pos = 0;
        let mut distance = 0;

        for c in input.trim().chars() {
            let mut travel = 0;
            loop {
                pos = (pos + 1) % colors.len();
                travel += 1;
                if colors[pos] == c {
                    break;
                }
            }
            distance += travel;
        }

        distance.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        // we can calculate distance between points easily, because
        // we have cyclic pattern - distance = (b + 6 - a - 1) % 6 + 1.
        // so just calculate count of colors inside input,
        // and take best one in greedy way.
        let mut count: [usize; 6] = [0; 6]; // [r, o, y, g, b, v];
        for b in input.trim().bytes() {
            let idx = match b {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => unreachable!(),
            };
            count[idx] += 1;
        }

        let mut total = 0;
        let mut pos: usize = 0; // start from r
        while count.iter().any(|&c| c > 0) {
            // process currently selected color - because it's optimal
            if count[pos] > 0 {
                total += count[pos] * 6;
                count[pos] = 0;
                continue;
            }

            let mut best_color = 0;
            let mut best_dist = 0;

            // take best one
            for color in 0..6 {
                if count[color] == 0 {
                    continue;
                }

                // distance between 1 and 6
                let distance = (color + 5 - pos) % 6 + 1;
                if distance > best_dist {
                    best_dist = distance;
                    best_color = color;
                }
            }

            total += best_dist;
            count[best_color] -= 1;
            pos = best_color;
        }

        total.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"obbvb";
    const INPUT2: &'static str = "roygbv";
    const INPUT3: &'static str = "vbgyor";
    const INPUT4: &'static str = "vvvvvv";

    const INPUT5: &'static str = "rybryb";
    const INPUT6: &'static str = "vrvbvg";
    const INPUT7: &'static str = "groovyyoyo";
    const INPUT8: &'static str = "roygbvroygbvroygbv";

    #[test]
    fn day02_part1() {
        for (input, expect) in [
            (INPUT, "16"),
            (INPUT2, "11"),
            (INPUT3, "30"),
            (INPUT4, "35"),
        ] {
            let actual = SecondSolution::part1(input);
            assert_eq!(actual, expect);
        }
    }

    #[test]
    fn day02_part2() {
        for (input, expect) in [
            (INPUT5, "32"),
            (INPUT6, "33"),
            (INPUT7, "55"),
            (INPUT8, "103"),
        ] {
            let actual = SecondSolution::part2(input);
            assert_eq!(actual, expect);
        }
    }
}
