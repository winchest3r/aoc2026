use std::collections::{HashMap, HashSet, VecDeque};

use crate::{
    aoc2026::Solution,
    utils::{Point, SPLIT_PATTERN},
};

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;

const DOOR_PAIRS: usize = 12;

#[derive(Debug)]
struct Transition {
    terms: Vec<(usize, i64)>, // (index in dist vector, number of occurrences)
    extra: i64,               // number of steps crossing between adjacent child rooms
}

/// Recursive and mundane modes
/// has same size inside example and input.
///
/// So  we can save only points with empty
/// spaces.
#[derive(Debug)]
struct Room {
    rec: Vec<Vec<u8>>,
    mun: HashSet<Point>,
}

pub struct TwelfthSolution;

impl Solution for TwelfthSolution {
    fn part1(input: &str) -> String {
        let rooms = parse_input(input);

        let mut labels: Vec<u8> = rooms.keys().copied().collect();
        labels.sort_unstable();

        let n = rooms[&labels[0]].rec.len();

        assert!(n % 2 == 1);

        let room_ids: HashMap<u8, usize> = labels
            .iter()
            .enumerate()
            .map(|(i, &label)| (label, i))
            .collect();

        // build the initial distance vector and fixed transitions
        let (distances, transitions) = build_transitions(&rooms, &labels, &room_ids, n);

        // eight additional recursive expansions
        let distances = expand_distances(distances, &transitions, 8);

        let t = room_ids[&b'T'];

        distances[state_index(t, WEST, EAST)]
            .expect("must have path from west to east")
            .to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        "done!".to_string()
    }
}

fn pair_index(from: usize, to: usize) -> usize {
    assert_ne!(from, to);
    let compressed_to = if to < from { to } else { to - 1 };
    from * 3 + compressed_to
}

fn state_index(room: usize, from: usize, to: usize) -> usize {
    room * DOOR_PAIRS + pair_index(from, to)
}

fn expand_mundane(parent: &Room, rooms: &HashMap<u8, Room>, n: usize) -> Vec<bool> {
    let size = n * n;
    let mut grid = vec![false; size * size];

    for tile_y in 0..n {
        for tile_x in 0..n {
            let child_label = parent.rec[tile_y][tile_x];
            let child = &rooms[&child_label];

            for local_y in 0..n {
                for local_x in 0..n {
                    let x = tile_x * n + local_x;
                    let y = tile_y * n + local_y;

                    grid[y * size + x] = child
                        .mun
                        .contains(&Point::new(local_x as i64, local_y as i64));
                }
            }
        }
    }

    grid
}

fn door_position(door: usize, size: usize) -> (usize, usize) {
    let mid = size / 2;

    match door {
        NORTH => (mid, 0),
        EAST => (size - 1, mid),
        SOUTH => (mid, size - 1),
        WEST => (0, mid),
        _ => unreachable!(),
    }
}

fn visit(
    next: usize,
    current: usize,
    grid: &[bool],
    dist: &mut [usize],
    prev: &mut [usize],
    queue: &mut VecDeque<usize>,
) {
    if grid[next] && dist[next] == usize::MAX {
        dist[next] = dist[current] + 1;
        prev[next] = current;
        queue.push_back(next);
    }
}

fn bfs(grid: &[bool], size: usize, start: usize) -> (Vec<usize>, Vec<usize>) {
    let mut dist = vec![usize::MAX; grid.len()];
    let mut prev = vec![usize::MAX; grid.len()];
    let mut queue = VecDeque::new();

    dist[start] = 0;
    prev[start] = start;
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let x = current % size;
        let y = current / size;

        if y > 0 {
            visit(
                current - size,
                current,
                grid,
                &mut dist,
                &mut prev,
                &mut queue,
            );
        }
        if x + 1 < size {
            visit(current + 1, current, grid, &mut dist, &mut prev, &mut queue);
        }
        if y + 1 < size {
            visit(
                current + size,
                current,
                grid,
                &mut dist,
                &mut prev,
                &mut queue,
            );
        }
        if x > 0 {
            visit(current - 1, current, grid, &mut dist, &mut prev, &mut queue);
        }
    }

    (dist, prev)
}

fn reconstruct_path(prev: &[usize], start: usize, end: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut current = end;

    loop {
        path.push(current);
        if current == start {
            break;
        }

        current = prev[current];
    }

    path.reverse();
    path
}

fn direction(from: usize, to: usize, size: usize) -> usize {
    let fx = from % size;
    let fy = from / size;

    let tx = to % size;
    let ty = to / size;

    match (tx as isize - fx as isize, ty as isize - fy as isize) {
        (0, -1) => NORTH,
        (1, 0) => EAST,
        (0, 1) => SOUTH,
        (-1, 0) => WEST,
        _ => unreachable!("path contains nonadjacent cells"),
    }
}

fn build_transitions(
    rooms: &HashMap<u8, Room>,
    labels: &[u8],
    room_ids: &HashMap<u8, usize>,
    n: usize,
) -> (Vec<Option<i64>>, Vec<Option<Transition>>) {
    let state_count = labels.len() * DOOR_PAIRS;

    let mut distances = vec![None; state_count];
    let mut transitions: Vec<Option<Transition>> = (0..state_count).map(|_| None).collect();

    let size = n * n;

    for (room_id, &label) in labels.iter().enumerate() {
        let parent = &rooms[&label];

        // first expansion: recursive grid + mundane children
        let grid = expand_mundane(parent, rooms, n);

        // BFS from each of the four external doors
        for src in 0..4 {
            let (sx, sy) = door_position(src, size);
            let start = sy * size + sx;

            let (dist, prev) = bfs(&grid, size, start);

            for dst in 0..4 {
                if src == dst {
                    continue;
                }

                let (dx, dy) = door_position(dst, size);
                let end = dy * size + dx;

                // these doors are disconnected
                if dist[end] == usize::MAX {
                    continue;
                }

                let row = state_index(room_id, src, dst);

                distances[row] = Some(dist[end] as i64);

                // reconstruct the unique path
                let path = reconstruct_path(&prev, start, end);

                // split path whenever it crosses child-room boundary
                let mut segments = Vec::new();
                let mut segment_start = 0;

                for i in 1..path.len() {
                    let p0 = path[i - 1];
                    let p1 = path[i];

                    let x0 = p0 % size;
                    let y0 = p0 / size;

                    let x1 = p1 % size;
                    let y1 = p1 / size;

                    if x0 / n != x1 / n || y0 / n != y1 / n {
                        segments.push((segment_start, i - 1));
                        segment_start = i;
                    }
                }

                segments.push((segment_start, path.len() - 1));

                // count how often we traverse each childroom door pair
                let mut coefficients = vec![0; state_count];

                for (segment_id, &(lo, hi)) in segments.iter().enumerate() {
                    let first = path[lo];
                    let last = path[hi];

                    let x = first % size;
                    let y = first / size;

                    let tile_x = x / n;
                    let tile_y = y / n;

                    // determine entry and exit doors of this child room
                    let entry = if lo == 0 {
                        src
                    } else {
                        direction(first, path[lo - 1], size)
                    };

                    let exit = if hi + 1 == path.len() {
                        dst
                    } else {
                        direction(last, path[hi + 1], size)
                    };

                    debug_assert_ne!(entry, exit);

                    let child_label = parent.rec[tile_y][tile_x];
                    let child_id = room_ids[&child_label];

                    let col = state_index(child_id, entry, exit);

                    coefficients[col] += 1;

                    // this assertion also verifies that the entire segment
                    // belongs to the same child room
                    debug_assert!(
                        path[lo..=hi]
                            .iter()
                            .all(|&p| { (p % size) / n == tile_x && (p / size) / n == tile_y })
                    );

                    let _ = segment_id;
                }

                // onvert the dense temporary row to sparse storage
                let terms = coefficients
                    .into_iter()
                    .enumerate()
                    .filter(|(_, count)| *count != 0)
                    .collect();

                // every change of child room costs one movement step
                let extra = (segments.len() - 1) as i64;

                transitions[row] = Some(Transition { terms, extra });
            }
        }
    }

    (distances, transitions)
}

fn parse_input(input: &str) -> HashMap<u8, Room> {
    let room_separator: String = SPLIT_PATTERN.to_string() + "\n";
    let mut result = HashMap::new();

    for room_input in input.split(&room_separator) {
        let mut room_iter = room_input.split(SPLIT_PATTERN);
        let room_label = room_iter.next().unwrap();
        let room_rec = room_iter.next().unwrap();
        let room_mun = room_iter.next().unwrap();

        let label = room_label[6..].bytes().next().unwrap();

        let mut rec: Vec<Vec<u8>> = Vec::new();
        for room_rec_line in room_rec.trim().lines().map(|l| l.trim()) {
            let mut rec_row = Vec::new();
            for b in room_rec_line.bytes() {
                rec_row.push(b);
            }
            rec.push(rec_row);
        }

        let mut mun: HashSet<Point> = HashSet::new();
        for (y, room_mun_line) in room_mun.trim().lines().map(|l| l.trim()).enumerate() {
            for (x, b) in room_mun_line.bytes().enumerate() {
                if b == b'.' {
                    let p = Point::new(x as i64, y as i64);
                    mun.insert(p);
                }
            }
        }
        result.insert(label, Room { rec, mun });
    }

    result
}

fn expand_distances(
    mut distances: Vec<Option<i64>>,
    transitions: &[Option<Transition>],
    iterations: usize,
) -> Vec<Option<i64>> {
    for _ in 0..iterations {
        let mut next = vec![None; distances.len()];

        for (row, transition) in transitions.iter().enumerate() {
            let Some(transition) = transition else {
                continue;
            };

            let mut value = transition.extra;

            for &(col, count) in &transition.terms {
                let d = distances[col].expect("Transition references an unreachable door pair");

                value += count * d;
            }

            next[row] = Some(value);
        }

        distances = next;
    }

    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn day12_part1() {
        let actual = TwelfthSolution::part1(INPUT);
        assert_eq!(actual, "19472200");
    }
}
