use crate::aoc2026::Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Option<Self> {
        if lo > hi { None } else { Some(Self { lo, hi }) }
    }

    fn intersect(self, other: Self) -> Option<Self> {
        Self::new(
            std::cmp::max(self.lo, other.lo),
            std::cmp::min(self.hi, other.hi),
        )
    }

    fn len(self) -> i128 {
        self.hi - self.lo + 1
    }
}

pub struct EleventhSolution;

impl Solution for EleventhSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut acc: i64 = 2026;
        for ins in input.trim().lines() {
            process_instruction(ins, &mut acc);
        }
        acc.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let mut intervals = vec![Interval::new(2026, 2026).unwrap()];

        for ins in input.trim().lines().rev() {
            intervals = reverse_instruction(ins, intervals);
        }

        intervals.iter().map(|i| i.len()).sum::<i128>().to_string()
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

fn reverse_instruction(ins: &str, intervals: Vec<Interval>) -> Vec<Interval> {
    // process instruction in reverse order using intervals to save all possibilities

    let (operation, condition) = match ins.split_once(" if ") {
        Some((op, cond)) => (op, Some(cond)),
        None => (ins, None),
    };
    let operation = operation.strip_prefix("acc = ").unwrap();

    let (is_add, constant) = if let Some((_, rhs)) = operation.split_once(" + ") {
        (true, rhs.parse::<i128>().unwrap())
    } else {
        let (lhs, _) = operation.split_once(" - ").unwrap();
        (false, lhs.parse::<i128>().unwrap())
    };

    let mut result = Vec::new();

    for interval in intervals {
        // reverse arithmetic operation
        let previous = if is_add {
            Interval::new(interval.lo - constant, interval.hi - constant).unwrap()
        } else {
            Interval::new(constant - interval.hi, constant - interval.lo).unwrap()
        };

        // instruction was executed
        let executed = match condition {
            Some(cond) => {
                let (op, rhs) = parse_condition(cond);
                let allowed = match op {
                    "<" => Interval::new(i128::MIN, rhs - 1).unwrap(),
                    ">" => Interval::new(rhs + 1, i128::MAX).unwrap(),
                    _ => unreachable!(),
                };
                previous.intersect(allowed)
            }
            None => Some(previous),
        };
        if let Some(i) = executed {
            result.push(i);
        }

        // instruction was skipped
        if let Some(cond) = condition {
            let (op, rhs) = parse_condition(cond);
            let skipped = match op {
                "<" => Interval::new(rhs, i128::MAX).unwrap(),
                ">" => Interval::new(i128::MIN, rhs).unwrap(),
                _ => unreachable!(),
            };
            if let Some(i) = interval.intersect(skipped) {
                result.push(i);
            }
        }
    }

    // normalize in case of collision in intervals
    normalize(result)
}

fn parse_condition(cond: &str) -> (&str, i128) {
    let cond = cond.strip_prefix("acc ").unwrap();
    let (op, rhs) = cond.split_once(' ').unwrap();
    (op, rhs.parse().unwrap())
}

fn normalize(mut intervals: Vec<Interval>) -> Vec<Interval> {
    //remove all intersected intervals

    intervals.sort_unstable_by_key(|i| i.lo);

    let mut result: Vec<Interval> = Vec::new();

    for interval in intervals {
        if let Some(last) = result.last_mut() {
            if interval.lo <= last.hi.saturating_add(1) {
                last.hi = std::cmp::max(last.hi, interval.hi);
                continue;
            }
        }
        result.push(interval);
    }

    result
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
