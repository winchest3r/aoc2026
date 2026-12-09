use crate::aoc2026::Solution;

/// Structure to represent state of cell.
/// None is unknown
/// Some(false) is must not connect
/// Some(true) must connect
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cell {
    up: Option<bool>,
    down: Option<bool>,
    right: Option<bool>,
    left: Option<bool>,
}

impl Cell {
    pub const OBSTRUCTION: Cell = Cell::new(Some(false), Some(false), Some(false), Some(false));
    pub const UNKNOWN: Cell = Cell::new(None, None, None, None);
    pub const VERTICAL: Cell = Cell::new(Some(true), Some(true), Some(false), Some(false));
    pub const HORIZONTAL: Cell = Cell::new(Some(false), Some(false), Some(true), Some(true));
    pub const BELOW_RIGHT: Cell = Cell::new(Some(false), Some(true), Some(true), Some(false));
    pub const BELOW_LEFT: Cell = Cell::new(Some(false), Some(true), Some(false), Some(true));
    pub const ABOVE_RIGHT: Cell = Cell::new(Some(true), Some(false), Some(true), Some(false));
    pub const ABOVE_LEFT: Cell = Cell::new(Some(true), Some(false), Some(false), Some(true));

    pub const fn new(
        up: Option<bool>,
        down: Option<bool>,
        right: Option<bool>,
        left: Option<bool>,
    ) -> Self {
        Self {
            up,
            down,
            right,
            left,
        }
    }

    fn connections(self) -> usize {
        [self.up, self.down, self.right, self.left]
            .iter()
            .filter(|&&v| v == Some(true))
            .count()
    }

    fn is_obstruction(self) -> bool {
        self == Self::OBSTRUCTION
    }

    fn solve(&mut self) -> bool {
        let mut changed = false;

        // trace must have 2 connections only
        let connected = self.connections();
        if connected == 2 {
            changed |= set_cell_slot(&mut self.up, Some(false));
            changed |= set_cell_slot(&mut self.down, Some(false));
            changed |= set_cell_slot(&mut self.right, Some(false));
            changed |= set_cell_slot(&mut self.left, Some(false));
        }

        // update all disconnected in case of trace
        let disconnected = [self.up, self.down, self.right, self.left]
            .iter()
            .filter(|&&v| v == Some(false))
            .count();
        if disconnected == 2 {
            if self.up.is_none() {
                changed |= set_cell_slot(&mut self.up, Some(true));
            }
            if self.down.is_none() {
                changed |= set_cell_slot(&mut self.down, Some(true));
            }
            if self.right.is_none() {
                changed |= set_cell_slot(&mut self.right, Some(true));
            }
            if self.left.is_none() {
                changed |= set_cell_slot(&mut self.left, Some(true));
            }
        }

        changed
    }
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Cell::OBSTRUCTION,
            b'.' => Cell::UNKNOWN,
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
    result
}

fn set_cell_slot(slot: &mut Option<bool>, value: Option<bool>) -> bool {
    if slot.is_none() && value.is_some() {
        *slot = value;
        true
    } else {
        false
    }
}

fn deduce_partial_solution(grid: &mut Vec<Vec<Cell>>) {
    let height = grid.len();
    let width = grid[0].len();

    loop {
        let mut changed = false;

        // work with copy to avoid problems
        let mut next = grid.to_vec();

        for y in 0..height {
            for x in 0..width {
                let cell = grid[y][x];

                if cell.is_obstruction() {
                    continue;
                }

                let mut new_cell = cell;

                // corners
                if y == 0 {
                    set_cell_slot(&mut new_cell.up, Some(false));
                }
                if y + 1 == height {
                    set_cell_slot(&mut new_cell.down, Some(false));
                }
                if x == 0 {
                    set_cell_slot(&mut new_cell.left, Some(false));
                }
                if x + 1 == width {
                    set_cell_slot(&mut new_cell.right, Some(false));
                }

                // constraints
                if y > 0 {
                    let neighbor = grid[y - 1][x];
                    set_cell_slot(&mut new_cell.up, neighbor.down);
                }
                if y + 1 < height {
                    let nb = grid[y + 1][x];
                    set_cell_slot(&mut new_cell.down, nb.up);
                }
                if x > 0 {
                    let nb = grid[y][x - 1];
                    set_cell_slot(&mut new_cell.left, nb.right);
                }
                if x + 1 < width {
                    let nb = grid[y][x + 1];
                    set_cell_slot(&mut new_cell.right, nb.left);
                }

                new_cell.solve();

                if new_cell != cell {
                    next[y][x] = new_cell;
                    changed = true;
                }
            }
        }

        *grid = next;
        if !changed {
            break;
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
