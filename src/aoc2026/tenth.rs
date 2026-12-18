use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use crate::{aoc2026::Solution, utils::SPLIT_PATTERN};

struct Grid {
    neighbors: Vec<[Option<u16>; 4]>, // there is at most side 100 in input data
    shelters: Vec<u16>,
    // more data for A*
    distances: Vec<Vec<u16>>,  // distances[position][shelter_idx]
    distance_values: Vec<u16>, // all unique finite distances sorted
}

type State = Vec<u16>;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

pub struct TenthSolution;

impl Solution for TenthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let grids = parse_input(input);
        let mut total = 1;

        for (grid, start) in grids {
            total *= walk_grid(&grid, &start);
        }

        total.to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        // Bfs too slow in case of bit amount of robots
        // thou it works with big grid data.
        //

        let grids = parse_input(input);
        let mut total = 1;

        for (grid, start) in grids.into_iter() {
            total *= walk_grid_simultaniously(&grid, start);
        }

        total.to_string()
    }
}

/// Returns walkable points, starting points and exit points.
fn parse_input(input: &str) -> Vec<(Grid, State)> {
    let mut result = Vec::new();

    for region in input.split(SPLIT_PATTERN) {
        let lines: Vec<_> = region.trim().lines().map(|l| l.trim()).collect();
        if lines.is_empty() {
            continue;
        }

        let height = lines.len();
        let width = lines[0].len();

        let mut walkable = vec![false; width * height];
        let mut start = Vec::new();
        let mut shelters = Vec::new();

        for (y, line) in lines.iter().enumerate() {
            for (x, b) in line.bytes().enumerate() {
                let idx = y * width + x;
                if b == b'#' {
                    continue;
                }

                walkable[idx] = true;
                match b {
                    b'@' => start.push(idx as u16),
                    b'S' => shelters.push(idx as u16),
                    _ => {}
                }
            }
        }

        let mut neighbors = vec![[None; 4]; width * height];
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                if !walkable[idx] {
                    continue;
                }

                if y > 0 && walkable[idx - width] {
                    neighbors[idx][UP] = Some((idx - width) as u16);
                }
                if x + 1 < width && walkable[idx + 1] {
                    neighbors[idx][RIGHT] = Some((idx + 1) as u16);
                }
                if y + 1 < height && walkable[idx + width] {
                    neighbors[idx][DOWN] = Some((idx + width) as u16);
                }
                if x > 0 && walkable[idx - 1] {
                    neighbors[idx][LEFT] = Some((idx - 1) as u16);
                }
            }
        }

        // calculate distances from points to shelters
        let mut distances = vec![vec![u16::MAX; shelters.len()]; width * height];
        for (shelter_idx, &shelter) in shelters.iter().enumerate() {
            let mut queue = VecDeque::new();
            distances[shelter as usize][shelter_idx] = 0;
            queue.push_back(shelter);

            while let Some(p) = queue.pop_front() {
                let next_dist = distances[p as usize][shelter_idx] + 1;
                for direction in 0..4 {
                    let Some(next) = neighbors[p as usize][direction] else {
                        continue;
                    };
                    let d = &mut distances[next as usize][shelter_idx];
                    if *d == u16::MAX {
                        *d = next_dist;
                        queue.push_back(next);
                    }
                }
            }
        }

        let mut distance_values: Vec<u16> = distances
            .iter()
            .flatten()
            .copied()
            .filter(|&d| d != u16::MAX)
            .collect();

        start.sort_unstable();
        shelters.sort_unstable();
        distance_values.sort_unstable();
        distance_values.dedup();
        result.push((
            Grid {
                neighbors,
                shelters,
                distances,
                distance_values,
            },
            start,
        ));
    }

    result
}

fn walk_grid(grid: &Grid, start: &[u16]) -> u64 {
    let mut shelters = grid.shelters.clone();
    let mut results = 0;

    for &p in start {
        results += walk_single_dfs(grid, p, &mut shelters);
    }

    results
}

fn walk_single_dfs(grid: &Grid, start: u16, shelters: &mut Vec<u16>) -> u64 {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(start);
    queue.push_back((start, 0));

    while let Some((p, dist)) = queue.pop_front() {
        // remove used shelter and return distance
        if let Some(idx) = shelters.iter().position(|&s| s == p) {
            shelters.swap_remove(idx);
            return dist;
        }

        for direction in 0..4 {
            let Some(next) = grid.neighbors[p as usize][direction] else {
                continue;
            };

            if visited.insert(next) {
                queue.push_back((next, dist + 1));
            }
        }
    }

    unreachable!()
}

/// Move all robots simultaniously.
fn apply_move(grid: &Grid, robots: &[u16], dir: usize) -> State {
    let mut next = Vec::with_capacity(robots.len());

    for &p in robots {
        let new_pos = match grid.neighbors[p as usize][dir] {
            Some(candidate) if robots.binary_search(&candidate).is_err() => candidate,
            _ => p,
        };
        next.push(new_pos);
    }
    next.sort_unstable();
    next
}

fn augment(
    robot: usize,
    state: &[u16],
    threshold: u16,
    distances: &[Vec<u16>],
    seen: &mut [bool],
    shelter_to_robot: &mut [Option<usize>],
) -> bool {
    // try to assign shelter to other robot related to param robot
    // if other robot wants an occupied shelter try to move its current owner to another shelter
    // continue recursively until everyone has a shelter or no valid assignment exists

    for shelter in 0..state.len() {
        if seen[shelter] || distances[state[robot] as usize][shelter] > threshold {
            continue;
        }

        seen[shelter] = true;

        let previous = shelter_to_robot[shelter];

        if previous.is_none()
            || augment(
                previous.unwrap(),
                state,
                threshold,
                distances,
                seen,
                shelter_to_robot,
            )
        {
            shelter_to_robot[shelter] = Some(robot);
            return true;
        }
    }

    false
}

fn can_match(state: &[u16], threshold: u16, distances: &[Vec<u16>]) -> bool {
    // check if with current state we can have all shelters for all robots
    let n = state.len();
    let mut shelter_to_robot = vec![None; n];

    for robot in 0..n {
        let mut seen = vec![false; n];

        if !augment(
            robot,
            state,
            threshold,
            distances,
            &mut seen,
            &mut shelter_to_robot,
        ) {
            return false;
        }
    }

    true
}

fn heuristic(state: &[u16], grid: &Grid) -> u64 {
    // we can represent a* heuristic just like binary search
    // check matches related to every robot for current state
    // resulting value will have minimum possible cost for current state

    let values = &grid.distance_values;
    let mut lo = 0;
    let mut hi = values.len() - 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if can_match(state, values[mid], &grid.distances) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    values[lo] as u64
}

fn walk_grid_simultaniously(grid: &Grid, mut start: State) -> u64 {
    start.sort_unstable();

    // (estimated total cost, actual cost, state)
    let mut queue: BinaryHeap<Reverse<(u64, u64, State)>> = BinaryHeap::new();

    // best known distance to each state
    let mut distances: HashMap<State, u64> = HashMap::new();

    let h = heuristic(&start, grid);

    distances.insert(start.clone(), 0);
    queue.push(Reverse((h, 0, start)));

    // total cost needed just for heap sorting
    while let Some(Reverse((_, cost, robots))) = queue.pop() {
        // ignore outdated queue entries
        if distances.get(&robots) != Some(&cost) {
            continue;
        }

        // all robots occupy different shelters
        if robots
            .iter()
            .all(|p| grid.shelters.binary_search(p).is_ok())
        {
            return cost;
        }

        for dir in 0..4 {
            let next = apply_move(grid, &robots, dir);
            if next == robots {
                continue;
            }
            let next_cost = cost + 1;
            if distances.get(&next).is_some_and(|&old| old <= next_cost) {
                continue;
            }
            let h = heuristic(&next, grid);
            distances.insert(next.clone(), next_cost);

            queue.push(Reverse((next_cost + h, next_cost, next)));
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
