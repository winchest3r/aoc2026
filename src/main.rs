pub mod aoc2026;
pub mod utils;

use std::{
    fmt::Write,
    hint::black_box,
    time::{Duration, Instant},
};

use aoc2026::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("Usage: {} <day[1..=12]|--total>", args[0]);
        return;
    }

    if args[1] == "--total" {
        println!("benchmarking all (10 secs at most)...");
        run_all(10);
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

    let (output, _) = run(day, 100);
    println!("{output}");
}

/// Main run function. Returns output info and elapsed time.
fn run(day: u8, default_iterations: u32) -> (String, Duration) {
    match day {
        1 => run_day::<FirstSolution>(day, default_iterations),
        2 => run_day::<SecondSolution>(day, default_iterations),
        3 => run_day::<ThirdSolution>(day, default_iterations),
        4 => run_day::<FourthSolution>(day, default_iterations),
        5 => run_day::<FifthSolution>(day, default_iterations),
        6 => run_day::<SixthSolution>(day, default_iterations),
        7 => run_day::<SeventhSolution>(day, 1), // slow linear solver :(
        8 => run_day::<EighthSolution>(day, default_iterations),
        9 => run_day::<NinthSolution>(day, 1), // slow backtracking solver :(
        10 => run_day::<TenthSolution>(day, 1), // slow A* realization :(
        11 => run_day::<EleventhSolution>(day, default_iterations),
        12 => run_day::<TwelfthSolution>(day, 1), // slow traversal algorithm :(
        other => {
            if (1u8..=12u8).contains(&other) {
                (format!("unimpl"), Duration::ZERO)
            } else {
                panic!("Forbidden value for task day: {other}");
            }
        }
    }
}

fn run_all(default_iterations: u32) {
    let mut total = Duration::ZERO;

    let mut days = Vec::new();
    for day in 1..=12 {
        let (s, d) = run(day, default_iterations);
        if s != "unimpl" {
            days.push(day);
        }
        total += d;
    }
    println!("---days{:?}---", days);
    println!("[{:>10}] :total_exec", format_duration(total));
}

/// Simple benchmark with selected amount of iterations.
fn benchmark<F, R>(mut f: F, iterations: u32) -> (R, Duration)
where
    F: FnMut() -> R,
{
    // warmup
    for _ in 0..5 {
        black_box(f());
    }

    let mut elapsed = Duration::ZERO;
    let mut result = None;

    for _ in 0..iterations {
        let start = Instant::now();
        let res = black_box(f());
        elapsed += start.elapsed();
        result = Some(res);
    }

    (result.unwrap(), elapsed / iterations)
}

/// Duration formatting with closest prefix.
fn format_duration(d: Duration) -> String {
    if d.as_nanos() < 1000 {
        format!("{}ns", d.as_nanos())
    } else if d.as_micros() < 1000 {
        format!("{:.2}µs", d.as_secs_f64() * 1000000.0)
    } else if d.as_millis() < 1000 {
        format!("{:.2}ms", d.as_secs_f64() * 1000.0)
    } else {
        format!("{:.3}s", d.as_secs_f64())
    }
}

/// Run selected day. Returns output info and total elapsed time.
fn run_day<T: Solution>(day: u8, iterations: u32) -> (String, Duration) {
    let fname = format!("data/day{day:02}.txt");
    let input = std::fs::read_to_string(fname).unwrap();

    let (part1_res, part1_elapsed) = benchmark(|| T::part1(black_box(&input)), iterations);

    let (part2_res, part2_elapsed) = benchmark(|| T::part2(black_box(&input)), iterations);

    let total_elapsed = part1_elapsed + part2_elapsed;

    let mut result = String::new();
    writeln!(&mut result, "--------------day{day:2}--------------").unwrap();
    writeln!(
        &mut result,
        "[{:>10}] part1: {part1_res}",
        format_duration(part1_elapsed)
    )
    .unwrap();
    writeln!(
        &mut result,
        "[{:>10}] part2: {part2_res}",
        format_duration(part2_elapsed)
    )
    .unwrap();
    write!(
        &mut result,
        "[{:>10}] :total",
        format_duration(total_elapsed)
    )
    .unwrap();

    (result, total_elapsed)
}
