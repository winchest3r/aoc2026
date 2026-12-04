use crate::aoc2026::Solution;

pub struct FourthSolution;

impl Solution for FourthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut results = 0;
        for barcode in input.trim().lines().map(|l| l.trim()) {
            results += calc_min_k(barcode);
        }
        results.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let barcode: String = input.replace("\n", "");
        calc_min_k(&barcode).to_string()
    }
}

fn calc_min_k(barcode: &str) -> u64 {
    // O(n^2)
    // for prefix with size k
    for k in 1..=barcode.len() {
        // save pattern in slot-like vector
        let mut pattern = vec![None; k];
        // check if current size is valid for any barcode bytes pattern
        let valid = barcode.bytes().enumerate().all(|(i, b)| {
            // we don't care about '?' case
            if b == b'?' {
                return true;
            }
            // get slot in cycle way
            let slot = &mut pattern[i % k];
            // replace slow with new value and check previous value for equality
            !slot.replace(b).is_some_and(|prev| prev != b)
        });
        if valid {
            return k as u64;
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const INPUT2: &'static str = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn day04_part1() {
        let actual = FourthSolution::part1(INPUT);
        assert_eq!(actual, "16");
    }

    #[test]
    fn day04_part2() {
        let actual = FourthSolution::part2(INPUT2);
        assert_eq!(actual, "16");
    }
}
