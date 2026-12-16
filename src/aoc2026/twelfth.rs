use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use crate::{aoc2026::Solution, utils::SPLIT_PATTERN};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point {
    pub x: u128,
    pub y: u128,
}

impl Point {
    pub fn new(x: u128, y: u128) -> Self {
        Self { x, y }
    }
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
    fn part1(#[allow(unused)] input: &str) -> String {
        let rooms = parse_input(input);

        "idk".to_string()
    }
}

fn is_empty(rooms: &HashMap<u8, Room>, mut x: u128, mut y: u128, depth: u32) -> bool {
    // recursively finding point on map is the only way
    // just resolve (x, y) coordinate from recursive point to point in room sizes
    // and get label of room.
    //
    // room_x = x / n, room_y = y / n
    // local_x = x % n, local_y = y % n
    // update label at every recursion

    // input data and example are squares
    let n = rooms.values().next().unwrap().rec.len() as u128;
    let mut label = b'T'; // we start always with T

    // resolve
    for i in (1..=depth).rev() {
        let room = &rooms[&label];

        let scale = n.pow(i); // current recursive size
        let room_x = x / scale;
        let room_y = y / scale;

        label = room.rec[room_y as usize][room_x as usize];

        x %= scale;
        y %= scale;
    }

    rooms[&label]
        .mun
        .contains(&Point::new(x as u128, y as u128))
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
                    let p = Point::new(x as u128, y as u128);
                    mun.insert(p);
                }
            }
        }
        result.insert(label, Room { rec, mun });
    }

    result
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
