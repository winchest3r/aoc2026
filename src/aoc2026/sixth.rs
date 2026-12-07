use std::collections::VecDeque;

use crate::{aoc2026::Solution, utils::Point};

pub struct SixthSolution;

impl Solution for SixthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        // get connnections, make them undirectional
        // find all corners where less them 4 neighbors
        // simultaniously walk through from corners with bfs
        // vertex farthest the boundaries - middle

        let mut graph = get_connections(input);
        make_undirected(&mut graph);
        find_center(&graph).to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        // traverse graph and assign coordinates
        // we traverse from corner from first row to next one till the end
        // check all 8 possible rotations/reflections for three anchor points
        // find match related to other points in all rotations/reflections
        // apply found tranformation to searching point (2026) and get it's coords

        let mut graph = get_connections(input);
        make_undirected(&mut graph);

        let grid = make_grid(&graph);

        let t1 = Point::new(47, 30);
        let t2 = Point::new(29, 59);
        let t3 = Point::new(56, 35);

        let result = solve_grid_transform(&grid, 2026, t1, t2, t3);

        format!("{},{}", result.x, result.y)
    }
}

fn solve_grid_transform(
    grid: &[Option<Point>],
    sought_id: usize,
    t1: Point,
    t2: Point,
    t3: Point,
) -> Point {
    // get local coords for 1, 2, 3, sought (as indices)
    let p1 = grid[0].unwrap();
    let p2 = grid[1].unwrap();
    let p3 = grid[2].unwrap();
    let p2026 = grid[sought_id - 1].unwrap();

    // find transform and get result
    let (rotation, translation) = find_transform(p1, p2, p3, t1, t2, t3);

    transform(p2026, rotation) + translation
}

// resulting grid will contain all points without None.
fn make_grid(graph: &[Vec<usize>]) -> Vec<Option<Point>> {
    let len = graph.len();

    // find corner
    let start = graph.iter().position(|nb| nb.len() == 2).unwrap();

    // choose some ot its neighbors as X direction
    let mut first_row = vec![start, graph[start][0]];

    // get through edge until we get till opposite corner
    while graph[*first_row.last().unwrap()].len() != 2 {
        let &prev = first_row.last().unwrap();

        // next is edge with 3 neighbors
        let next = graph[prev]
            .iter()
            .copied()
            .find(|&v| v != first_row[first_row.len() - 2] && graph[v].len() < 4)
            .unwrap();

        first_row.push(next);
    }

    let mut results = vec![None; len];

    // assign all row by row
    let mut current_row = first_row;
    let mut previous_row: Vec<usize> = Vec::new();
    let mut y = 0;

    loop {
        for (x, &node) in current_row.iter().enumerate() {
            results[node] = Some(Point::new(x as i64, y));
        }
        // mark nodes which inside current and prev rows
        let mut excluded = vec![false; len];
        for &node in current_row.iter().chain(previous_row.iter()) {
            excluded[node] = true;
        }

        // find next row
        let mut next_row = Vec::with_capacity(current_row.len());
        for &node in &current_row {
            let next = graph[node].iter().copied().find(|&v| !excluded[v]);

            if let Some(next) = next {
                next_row.push(next);
            }
        }

        // leave in case of there is no more points
        if next_row.is_empty() {
            break;
        }

        previous_row = current_row;
        current_row = next_row;
        y += 1;
    }

    results
}

fn transform(p: Point, rotation: usize) -> Point {
    // transforms (rotates/reflects) point related rotation ordering
    // (just 0-7 index we took as ordering).
    match rotation {
        0 => Point::new(p.x, p.y),
        1 => Point::new(-p.y, p.x),
        2 => Point::new(-p.x, -p.y),
        3 => Point::new(p.y, -p.x),
        4 => Point::new(-p.x, p.y),
        5 => Point::new(p.x, -p.y),
        6 => Point::new(p.y, p.x),
        7 => Point::new(-p.y, -p.x),
        _ => unreachable!(),
    }
}

fn find_transform(
    p1: Point,
    p2: Point,
    p3: Point,
    t1: Point,
    t2: Point,
    t3: Point,
) -> (usize, Point) {
    // check all rotations for current translation
    for rotation in 0..8 {
        let a = transform(p1, rotation);
        let b = transform(p2, rotation);
        let c = transform(p3, rotation);

        // enough to check one point to get translation
        let trans = t1 - a;

        // enough to check other two points for transformation equality
        if (b + trans) == t2 && (c + trans) == t3 {
            return (rotation, trans);
        }
    }
    unreachable!()
}

fn find_center(graph: &[Vec<usize>]) -> usize {
    let len = graph.len();
    let mut dist = vec![usize::MAX; len];
    let mut queue: VecDeque<usize> = VecDeque::new();

    // init bfs with corners
    for (i, nb) in graph.iter().enumerate() {
        if nb.len() < 4 {
            dist[i] = 0;
            queue.push_back(i);
        }
    }

    // walk through from corners
    while let Some(u) = queue.pop_front() {
        for &v in &graph[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }

    // find vertex with max distance
    dist.iter().enumerate().max_by_key(|&(_, d)| d).unwrap().0 + 1 // +1 because it's index
}

fn get_connections(input: &str) -> Vec<Vec<usize>> {
    let mut len = 0;
    for line in input.trim().lines() {
        let (left, right) = line.split_once('-').unwrap();
        let a = left.parse::<usize>().unwrap();
        len = len.max(a);
        for b in right.split(',') {
            let b = b.parse::<usize>().unwrap();
            len = len.max(b);
        }
    }
    let mut result = vec![Vec::new(); len];

    for (left, right) in input
        .trim()
        .lines()
        .map(|l| l.trim().split_once('-').unwrap())
    {
        let a = left.parse::<usize>().unwrap() - 1;
        for b in right.split(',') {
            let b = b.parse::<usize>().unwrap() - 1;
            result[a].push(b);
        }
    }

    result
}

fn make_undirected(conn: &mut Vec<Vec<usize>>) {
    // flat vector to edge pairs and make reversed connections
    let edges: Vec<(usize, usize)> = conn
        .iter()
        .enumerate()
        .flat_map(|(a, nb)| nb.iter().map(move |&b| (a, b)))
        .collect();

    for (a, b) in edges {
        conn[b].push(a);
    }

    // remove dups
    for nb in conn {
        nb.sort_unstable();
        nb.dedup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn day06_part1() {
        let actual = SixthSolution::part1(INPUT);
        assert_eq!(actual, "6")
    }

    #[test]
    fn day06_part2() {
        let mut graph = get_connections(INPUT);
        make_undirected(&mut graph);

        let grid = make_grid(&graph);

        let t1 = Point::new(11, 20);
        let t2 = Point::new(10, 22);
        let t3 = Point::new(12, 20);

        let result = solve_grid_transform(&grid, 7, t1, t2, t3);

        assert_eq!(result, Point::new(12, 22))
    }
}
