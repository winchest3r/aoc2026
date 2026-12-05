use std::collections::{HashSet, VecDeque};

use crate::aoc2026::Solution;

enum Button {
    Basic(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

pub struct FifthSolution;

impl Solution for FifthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let buttons = get_buttons(input);
        let mut results = HashSet::new();
        press_three_buttons(&buttons, 0, 0, &mut results);
        results.iter().sum::<u64>().to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let buttons = get_buttons(input);
        get_all_reachable(&buttons).to_string()
    }
}

fn get_buttons(input: &str) -> Vec<Button> {
    let mut result = Vec::new();
    for s in input.trim().split_whitespace() {
        let content = &s[1..s.len() - 1];
        if content.starts_with("*") {
            let val = content[1..].parse::<u8>().unwrap();
            result.push(Button::Mul(val));
        } else if content.starts_with("/") {
            let val = content[1..].parse::<u8>().unwrap();
            result.push(Button::Div(val));
        } else if content == "oct" {
            result.push(Button::Oct);
        } else if content == "bksp" {
            result.push(Button::Bksp);
        } else if content.contains("->") {
            let (a, b) = content.split_once("->").unwrap();
            result.push(Button::Replace(a.parse().unwrap(), b.parse().unwrap()));
        } else {
            result.push(Button::Basic(content.parse().unwrap()));
        }
    }
    result
}

fn press_three_buttons(buttons: &[Button], pressed: usize, value: u64, results: &mut HashSet<u64>) {
    results.insert(value);
    if pressed == 3 {
        return;
    }
    for button in buttons {
        let next = press_button(button, value);
        press_three_buttons(buttons, pressed + 1, next, results);
    }
}

fn get_all_reachable(buttons: &[Button]) -> u64 {
    // process all values in bfs way

    let mut results = [false; 10000];
    let mut queue = VecDeque::new();

    results[0] = true;
    queue.push_back(0);

    let mut summary: u64 = 0;
    while let Some(value) = queue.pop_front() {
        summary += value;
        for button in buttons {
            let next = press_button(button, value);
            if next <= 9999 && !results[next as usize] {
                queue.push_back(next);
                results[next as usize] = true;
            }
        }
    }

    summary
}

fn press_button(button: &Button, value: u64) -> u64 {
    match button {
        Button::Basic(a) => {
            if value == 0 {
                *a as u64
            } else {
                value * 10 + *a as u64
            }
        }
        Button::Mul(a) => value * *a as u64,
        Button::Div(a) => value / *a as u64,
        Button::Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<u64>()
            .unwrap(),
        Button::Oct => u64::from_str_radix(&format!("{:o}", value), 10).unwrap(),
        Button::Bksp => value / 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn day05_part1() {
        let actual = FifthSolution::part1(INPUT);
        assert_eq!(actual, "4268");
    }

    #[test]
    fn day05_part2() {
        let actual = FifthSolution::part2(INPUT);
        assert_eq!(actual, "35332647");
    }
}
