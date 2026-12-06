use std::collections::VecDeque;

use crate::aoc2026::Solution;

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
        let actual = SixthSolution::part2(INPUT);
        assert_eq!(actual, "idk")
    }
}
