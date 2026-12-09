use std::collections::HashMap;

use crate::{aoc2026::Solution, utils::Point};

/// Structure to represent state of cell.
/// false is an occupied direction (there is corner or cell with some constraints).
/// true is an empty direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cell {
    up: bool,
    down: bool,
    right: bool,
    left: bool,
}

impl Cell {
    /// Obstruction
    pub const ALL: Cell = Cell::new(true, true, true, true);
    /// Damaged (empty)
    pub const NONE: Cell = Cell::new(false, false, false, false);
    /// Vertical
    pub const VERTICAL: Cell = Cell::new(false, false, true, true);
    /// Horizontal
    pub const HORIZONTAL: Cell = Cell::new(true, true, false, false);
    /// Below right
    pub const BELOW_RIGHT: Cell = Cell::new(false, true, true, false);
    /// Below left
    pub const BELOW_LEFT: Cell = Cell::new(false, true, false, true);
    /// Above right
    pub const ABOVE_RIGHT: Cell = Cell::new(true, false, true, false);
    /// Above left
    pub const ABOVE_LEFT: Cell = Cell::new(true, false, false, true);

    pub const fn new(up: bool, down: bool, right: bool, left: bool) -> Self {
        Self {
            up,
            down,
            right,
            left,
        }
    }
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        match value {
            b'.' => Cell::ALL,
            b'#' => Cell::NONE,
            b'|' => Cell::VERTICAL,
            b'-' => Cell::HORIZONTAL,
            b'F' => Cell::BELOW_RIGHT,
            b'7' => Cell::BELOW_LEFT,
            b'L' => Cell::ABOVE_RIGHT,
            b'J' => Cell::ABOVE_LEFT,
            _ => unreachable!(),
        }
    }
}

pub struct NinthSolution;

impl Solution for NinthSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let mut grid = get_grid(input);
        deduce_partial_solution(&mut grid);
        get_cost(&grid).to_string()
    }
}

fn get_grid(input: &str) -> Vec<Vec<Cell>> {
    let mut result = Vec::new();
    for line in input.trim().lines().map(|l| l.trim()) {
        let mut row = Vec::new();
        for b in line.bytes() {
            row.push(b.into());
        }
        result.push(row);
    }

    for (y, row) in result.iter_mut().enumerate() {
        for (x, c) in row.iter_mut().enumerate() {
            // TODO: update constraits related to corners and neighbor cells
        }
    }

    result
}

fn deduce_partial_solution(grid: &mut Vec<Vec<Cell>>) {
    loop {
        // save changes distinctly and update all after parsing grid
        let mut changed: Vec<(Point, Cell)> = Vec::new();

        for (y, row) in grid.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                // TODO: check constraints and add possible cell
                // inside changed vector without changed it in place
            }
        }

        if changed.is_empty() {
            break;
        } else {
            for (p, c) in changed {
                // TODO: update cell in point
                // and update neighbors (probably or add them also in changed vector)
            }
        }
    }
}

fn get_cost(grid: &[Vec<Cell>]) -> usize {
    let mut result = 0;
    for (y, r) in grid.iter().enumerate() {
        for (x, &b) in r.iter().enumerate() {
            let base = match b {
                Cell::VERTICAL => 2,
                Cell::HORIZONTAL => 3,
                Cell::BELOW_RIGHT => 5,
                Cell::BELOW_LEFT => 7,
                Cell::ABOVE_RIGHT => 11,
                Cell::ABOVE_LEFT => 13,
                _ => 0,
            };
            result += base * (1 + y + 1000 * x);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"...#..
......
F...F.
L..7..
......
...#..
";

    const INPUT2: &'static str = r"F-7
|#|
L-J
";

    const INPUT3: &'static str = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn day09_part1() {
        for (input, expect) in [(INPUT, "290521"), (INPUT2, "50104"), (INPUT3, "1853455")] {
            let actual = NinthSolution::part1(input);
            assert_eq!(actual, expect);
        }
    }

    #[test]
    fn day09_part2() {
        let actual = NinthSolution::part2(INPUT);
        assert_eq!(actual, "idk");
    }
}
