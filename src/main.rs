pub mod aoc2026;
pub mod utils;

use std::time::Instant;

use aoc2026::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("Usage: {} <day[1..=12]>", args[0]);
        return;
    }

    let Ok(day) = args[1].parse::<u8>() else {
        println!("Error during argument parsing: must be a number");
        return;
    };

    if !(1u8..=12u8).contains(&day) {
        println!("Error during number range check: must be in range [1..=12]");
        return;
    }

    run(day);
}

fn run(day: u8) {
    match day {
        1 => run_day::<FirstSolution>(day),
        2 => run_day::<SecondSolution>(day),
        other => {
            if (1u8..=12u8).contains(&other) {
                println!("unimplemented day!")
            } else {
                panic!("Forbidden value for task day: {other}");
            }
        }
    }
}

fn run_day<T: Solution>(day: u8) {
    let fname = format!("data/day{day:02}.txt");
    let input = std::fs::read_to_string(fname).unwrap();

    let mut now = Instant::now();
    let part1_res = T::part1(&input);
    let part1_elapsed = now.elapsed();

    now = Instant::now();
    let part2_res = T::part2(&input);
    let part2_elapsed = now.elapsed();

    let total_elapsed = part1_elapsed + part2_elapsed;

    const SECS_IN_MICROSECS: f64 = 1000000.0;

    println!("--------------day{day:2}--------------");
    println!(
        "[{:.6}s] part1: {part1_res}",
        part1_elapsed.as_micros() as f64 / SECS_IN_MICROSECS
    );
    println!(
        "[{:.6}s] part2: {part2_res}",
        part2_elapsed.as_micros() as f64 / SECS_IN_MICROSECS
    );
    println!(
        "[{:.6}s] :total",
        total_elapsed.as_micros() as f64 / SECS_IN_MICROSECS
    )
}
