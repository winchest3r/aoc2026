use crate::aoc2026::Solution;

pub struct EleventhSolution;

impl Solution for EleventhSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut acc: i64 = 2026;
        for ins in input.trim().lines() {
            process_instruction(ins, &mut acc);
        }
        acc.to_string()
    }
}

fn process_instruction(ins: &str, acc: &mut i64) {
    // check condition
    if ins.contains("if") {
        let if_idx = ins.find("if").unwrap();
        let cond = &ins[if_idx + 7..]; // skip 'if acc '
        let rhs = cond[2..].parse::<i64>().unwrap();
        match cond.bytes().next().unwrap() {
            b'>' if *acc <= rhs => return,
            b'<' if *acc >= rhs => return,
            b'>' | b'<' => {}
            _ => unreachable!(),
        }
    }

    // process operation
    let operation = &ins[6..ins.find("if").map(|i| i - 1).unwrap_or(ins.len())];
    if operation.contains(" + ") {
        let (lhs, rhs) = operation.split_once(" + ").unwrap();
        let acc_val = *acc;
        match (lhs, rhs) {
            ("acc", val) => *acc = acc_val + val.parse::<i64>().unwrap(),
            (val, "acc") => *acc = val.parse::<i64>().unwrap() + acc_val,
            _ => unreachable!(),
        }
    } else if operation.contains(" - ") {
        let (lhs, rhs) = operation.split_once(" - ").unwrap();
        let acc_val = *acc;
        match (lhs, rhs) {
            ("acc", val) => *acc = acc_val - val.parse::<i64>().unwrap(),
            (val, "acc") => *acc = val.parse::<i64>().unwrap() - acc_val,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn day11_part1() {
        let actual = EleventhSolution::part1(INPUT);
        assert_eq!(actual, "3545");
    }

    #[test]
    fn day11_part2() {
        let actual = EleventhSolution::part2(INPUT);
        assert_eq!(actual, "40");
    }
}
