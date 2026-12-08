use crate::aoc2026::Solution;

pub struct EighthSolution;

impl Solution for EighthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let (seed, start, length) = parse_input(input);
        get_password(&seed, start, length)
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let (seed, mut start, length) = parse_input(input);
        start += 100000000000000;
        get_password(&seed, start, length)
    }
}

/// (seed, start, length)
fn parse_input(input: &str) -> (String, usize, usize) {
    let mut iter = input.trim().lines();
    let seed = iter.next().unwrap()[6..].to_string();
    let start = iter.next().unwrap()[16..].parse::<usize>().unwrap();
    let length = iter.next().unwrap()[17..].parse::<usize>().unwrap();
    (seed, start, length)
}

fn get_needed_step(seed_len: usize, start: usize, length: usize) -> usize {
    // (seed.len() + (N+1)N / 2) >= (pass_start+pass_len)
    // SUM(N) >= start+len-seed
    // 0.5 * n^2 + 0.5 * n - start + length - seed.len() >= 0

    let d = f64::sqrt(0.5 * 0.5 + 4.0 * 0.5 * (start + length - seed_len) as f64);
    let x = -0.5 + d / (2.0 * 0.5);
    x.ceil() as usize
}

fn get_char_at(seed: &[u8], mut idx: usize, mut step: usize) -> u8 {
    // idx starts from (start-1) and ends at (start+length-1)-1
    // offest = idx - prev_chunk_len
    // next_idx = (step - 1) + (step - 1 - offset)
    // next_idx = 2step - 2 - offset
    //
    // so while step > 0 -> calculate idx in case of idx > (len - step)
    // and assign len=prev_len and decrement step.
    // O(step), but part 2 has start > 100000000000000 so step is big

    // start len = seed.len() + SUM(step) should be enough
    let mut len = seed.len() + step * (step + 1) / 2;

    while step > 0 {
        let prev_len = len - step;

        if idx >= prev_len {
            let offset = idx - prev_len;
            idx = 2 * step - 2 - offset;
        }

        len = prev_len;
        step -= 1;
    }

    seed[idx]
}

fn get_password(seed: &str, start: usize, length: usize) -> String {
    let step = get_needed_step(seed.len(), start, length);
    ((start - 1)..(start + length - 1))
        .map(|idx| get_char_at(seed.as_bytes(), idx, step) as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn day08_part1() {
        let actual = EighthSolution::part1(INPUT);
        assert_eq!(actual, "dceacbed");
    }

    #[test]
    fn day08_part2() {
        let actual = EighthSolution::part2(INPUT);
        assert_eq!(actual, "edebcaac");
    }
}
