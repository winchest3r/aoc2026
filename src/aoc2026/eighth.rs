use crate::aoc2026::Solution;

pub struct EighthSolution;

impl Solution for EighthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let (seed, start, length) = parse_input(input);
        get_password_opt(&seed, start, length)
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let (seed, mut start, length) = parse_input(input);
        start += 100000000000000;
        get_password_opt(&seed, start, length)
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

fn find_step(seed_len: usize, idx: usize, step: usize) -> usize {
    // binary search of needed step (log(step))
    let mut left = 1;
    let mut right = step;

    while left < right {
        let mid = left + (right - left) / 2;
        // len = seed.len() + SUM(step) should be enough for check
        let len = seed_len + mid * (mid + 1) / 2;

        // if len of current chunk more than idx -> move right constraint
        if len > idx {
            right = mid;
        } else {
            left = mid + 1;
        }
    }

    left
}

fn get_char_at_opt(seed: &[u8], mut idx: usize, max_step: usize) -> u8 {
    // while index out out bound of seed length -> binary search
    while idx >= seed.len() {
        let step = find_step(seed.len(), idx, max_step);

        // prev_len = seed.len() + SUM(N-1)
        let prev_len = seed.len() + step * (step - 1) / 2;
        let offset = idx - prev_len;

        // next_idx = 2step - 2 - offset
        idx = 2 * step - 2 - offset;
    }

    seed[idx]
}

fn get_password_opt(seed: &str, start: usize, length: usize) -> String {
    // O(length*log(step)), probably worse (O(length*log^2(step)) or something)
    // but faster than last approach significantly)

    // maximum step still can be found with quadratic equation
    let step = get_needed_step(seed.len(), start, length);
    (start - 1..start - 1 + length)
        .map(|idx| get_char_at_opt(seed.as_bytes(), idx, step) as char)
        .collect()
}

#[allow(unused)]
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
        // find prev chunk len as curr len - curr step
        let prev_len = len - step;

        // in case of current idx more than chunk len - update it
        if idx >= prev_len {
            let offset = idx - prev_len;
            idx = 2 * step - 2 - offset;
        }

        // next iteration
        len = prev_len;
        step -= 1;
    }

    seed[idx]
}

#[allow(unused)]
fn get_password(seed: &str, start: usize, length: usize) -> String {
    // O(step*length)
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
