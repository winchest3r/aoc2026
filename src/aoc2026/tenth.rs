use std::collections::{HashSet, VecDeque};

use crate::{
    aoc2026::Solution,
    utils::{Point, SPLIT_PATTERN},
};

pub struct TenthSolution;

impl Solution for TenthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let grids = parse_input(input);
        let mut total = 1;

        for (grid, start, end) in grids {
            total *= walk_grid(&grid, &start, &end);
        }

        total.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let grids = parse_input(input);
        let mut total = 1;

        for (grid, start, end) in grids {
            total *= walk_grid_simultaniously(&grid, start, &end);
        }

        total.to_string()
    }
}

/// Returns walkable points, starting points and exit points.
fn parse_input(input: &str) -> Vec<(HashSet<Point>, Vec<Point>, Vec<Point>)> {
    let mut result = Vec::new();

    for grid in input.split(SPLIT_PATTERN) {
        let mut map = HashSet::new();
        let mut start = Vec::new();
        let mut exit = Vec::new();
        for (y, line) in grid.trim().lines().map(|l| l.trim()).enumerate() {
            for (x, b) in line.bytes().enumerate() {
                if b != b'#' {
                    let p = Point::new(x as i64, y as i64);
                    map.insert(p);
                    if b == b'@' {
                        start.push(p);
                    } else if b == b'S' {
                        exit.push(p);
                    }
                }
            }
        }
        result.push((map, start, exit));
    }

    result
}

fn walk_grid(grid: &HashSet<Point>, start: &[Point], end: &[Point]) -> u64 {
    let mut results: u64 = 0;
    let mut shelters: Vec<Point> = end.iter().cloned().collect();

    for &p in start {
        results += walk_single_dfs(grid, p, &mut shelters);
    }

    results
}

fn walk_single_dfs(grid: &HashSet<Point>, start: Point, shelters: &mut Vec<Point>) -> u64 {
    let mut visited = HashSet::new();
    let mut queue: VecDeque<(Point, u64)> = VecDeque::new();

    visited.insert(start);
    queue.push_back((start, 0));

    while let Some((p, dist)) = queue.pop_front() {
        // if found remove used shelter
        for i in 0..shelters.len() {
            if p == shelters[i] {
                shelters.remove(i);
                return dist;
            }
        }

        for dir in [Point::UP, Point::RIGHT, Point::DOWN, Point::LEFT] {
            let new_p = p + dir;
            if !grid.contains(&new_p) || visited.contains(&new_p) {
                continue;
            }
            visited.insert(new_p);
            queue.push_back((new_p, dist + 1));
        }
    }

    unreachable!()
}

/// Move all robots simultaniously.
fn apply_move(grid: &HashSet<Point>, robots: &[Point], dir: Point) -> Vec<Point> {
    let occupied: HashSet<Point> = robots.iter().copied().collect();

    robots
        .iter()
        .map(|&p| {
            let new_p = p + dir;
            if grid.contains(&new_p) && !occupied.contains(&new_p) {
                new_p
            } else {
                p
            }
        })
        .collect()
}

fn walk_grid_simultaniously(grid: &HashSet<Point>, start: Vec<Point>, shelters: &[Point]) -> u64 {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    // we save all start points as a state
    visited.insert(start.clone());
    queue.push_back((start, 0));

    while let Some((mut robots, dist)) = queue.pop_front() {
        if robots.iter().all(|p| shelters.contains(p)) {
            return dist;
        }
        robots.sort_unstable();

        for dir in [Point::UP, Point::RIGHT, Point::DOWN, Point::LEFT] {
            let next = apply_move(grid, &robots, dir);
            if visited.insert(next.clone()) {
                queue.push_back((next, dist + 1));
            }
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn day10_part1() {
        let actual = TenthSolution::part1(INPUT);
        assert_eq!(actual, "48384");
    }

    #[test]
    fn day10_part2() {
        let actual = TenthSolution::part2(INPUT);
        assert_eq!(actual, (21 * 16 * 34).to_string());
    }
}
