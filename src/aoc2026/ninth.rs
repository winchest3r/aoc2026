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

// direction indices for simplicity
const UP: usize = 0;
const DOWN: usize = 1;
const RIGHT: usize = 2;
const LEFT: usize = 3;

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

    fn slot(self, direction: usize) -> Option<bool> {
        // related to direction index

        match direction {
            UP => self.up,
            DOWN => self.down,
            RIGHT => self.right,
            LEFT => self.left,
            _ => unreachable!(),
        }
    }

    fn unknown_connections(self) -> usize {
        // check count of unknown neighbors

        [self.up, self.down, self.right, self.left]
            .iter()
            .filter(|v| v.is_none())
            .count()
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

    fn part2(#[allow(unused)] input: &str) -> String {
        let grid = get_grid(input);
        let solved = deduce_full_solution(grid).expect("must find final solution!!11!");
        get_cost(&solved).to_string()
    }
}

fn deduce_full_solution(grid: Vec<Vec<Cell>>) -> Option<Vec<Vec<Cell>>> {
    // backtracking solver - probably will be quite unefficient
    // we start from beginning and apply all possible constraints

    let mut grid = grid;

    // apply all local constraints
    if !propagate(&mut grid) {
        return None;
    }

    // apply global constraints
    if !is_viable(&grid) {
        return None;
    }

    // find unresolved connections
    let Some((y, x, direction)) = choose_branch(&grid) else {
        return Some(grid); // everything is determined at this point.
    };

    // try both possibilities
    for value in [true, false] {
        let mut next = grid.clone();
        let mut changed = false;

        if !set_edge(&mut next, y, x, direction, value, &mut changed) {
            continue;
        }

        if let Some(solution) = deduce_full_solution(next) {
            return Some(solution);
        }
    }

    None
}

fn set_edge(
    grid: &mut [Vec<Cell>],
    y: usize,
    x: usize,
    direction: usize,
    value: bool,
    changed: &mut bool,
) -> bool {
    // assign both ends to an edge so connections are symmetric always

    let height = grid.len();
    let width = grid[0].len();

    let (ny, nx, opposite) = match direction {
        UP if y > 0 => (y - 1, x, DOWN),
        DOWN if y + 1 < height => (y + 1, x, UP),
        RIGHT if x + 1 < width => (y, x + 1, LEFT),
        LEFT if x > 0 => (y, x - 1, RIGHT),
        _ => return false,
    };

    if !assign_cell_slot(grid, y, x, direction, value, changed) {
        return false;
    }

    if !assign_cell_slot(grid, ny, nx, opposite, value, changed) {
        return false;
    }

    true
}

fn choose_branch(grid: &[Vec<Cell>]) -> Option<(usize, usize, usize)> {
    // prioritize cells with fewer unknown connections
    // and among those cells with more confirmed connections

    let height = grid.len();
    let width = grid[0].len();

    let mut best: Option<(usize, usize, usize, usize)> = None;

    for y in 0..height {
        for x in 0..width {
            let cell = grid[y][x];

            if cell.is_obstruction() || cell.connections() == 2 {
                continue;
            }

            let unknown = cell.unknown_connections();

            if unknown == 0 {
                continue;
            }

            // prefer fewer unknowns then more confirmed connections
            let score = (unknown, usize::MAX - cell.connections());

            if best.is_none_or(|b| score < (b.0, b.1)) {
                let direction = [UP, DOWN, RIGHT, LEFT]
                    .into_iter()
                    .find(|&dir| {
                        if cell.slot(dir).is_some() {
                            return false;
                        }

                        let Some((ny, nx)) = neighbor(y, x, dir, height, width) else {
                            return false;
                        };

                        !grid[ny][nx].is_obstruction()
                    })
                    .unwrap();

                best = Some((score.0, score.1, y, x * 4 + direction));
            }
        }
    }

    best.map(|(_, _, y, encoded)| (y, encoded / 4, encoded % 4))
}

fn neighbor(
    y: usize,
    x: usize,
    direction: usize,
    height: usize,
    width: usize,
) -> Option<(usize, usize)> {
    match direction {
        UP if y > 0 => Some((y - 1, x)),
        DOWN if y + 1 < height => Some((y + 1, x)),
        RIGHT if x + 1 < width => Some((y, x + 1)),
        LEFT if x > 0 => Some((y, x - 1)),
        _ => None,
    }
}

fn is_viable(grid: &[Vec<Cell>]) -> bool {
    // check if grid is a closed loop without possibilities of premature loops

    let height = grid.len();
    let width = grid[0].len();

    let active_count = grid
        .iter()
        .flatten()
        .filter(|c| !c.is_obstruction())
        .count();

    // find starting cell
    let Some(start) = (0..height)
        .flat_map(|y| (0..width).map(move |x| (y, x)))
        .find(|&(y, x)| !grid[y][x].is_obstruction())
    else {
        return false;
    };

    // check potential connectivity
    let mut visited = vec![vec![false; width]; height];
    let mut stack = vec![start];
    visited[start.0][start.1] = true;

    let mut reachable = 0;

    while let Some((y, x)) = stack.pop() {
        reachable += 1;

        for dir in [UP, DOWN, RIGHT, LEFT] {
            let Some((ny, nx)) = neighbor(y, x, dir, height, width) else {
                continue;
            };

            if visited[ny][nx]
                || grid[ny][nx].is_obstruction()
                || grid[y][x].slot(dir) == Some(false)
            {
                continue;
            }

            visited[ny][nx] = true;
            stack.push((ny, nx));
        }
    }

    if reachable != active_count {
        return false;
    }

    // check confirmed components for premature loops
    let mut visited = vec![vec![false; width]; height];

    for y in 0..height {
        for x in 0..width {
            if visited[y][x] || grid[y][x].is_obstruction() {
                continue;
            }

            let mut component = Vec::new();
            let mut stack = vec![(y, x)];
            visited[y][x] = true;

            while let Some((cy, cx)) = stack.pop() {
                component.push((cy, cx));

                for dir in [UP, DOWN, RIGHT, LEFT] {
                    let Some((ny, nx)) = neighbor(cy, cx, dir, height, width) else {
                        continue;
                    };

                    if visited[ny][nx] || grid[cy][cx].slot(dir) != Some(true) {
                        continue;
                    }

                    visited[ny][nx] = true;
                    stack.push((ny, nx));
                }
            }

            let is_closed = component
                .iter()
                .all(|&(cy, cx)| grid[cy][cx].connections() == 2);

            if is_closed && component.len() != active_count {
                return false;
            }
        }
    }

    true
}

fn propagate(grid: &mut Vec<Vec<Cell>>) -> bool {
    // constraint propagation with local rules
    // cell cannot have more than 2 connections
    // cell must have at least 2 possible connections
    // if it has 2 connections all other must be false
    // connections to boundaries and obstructions are false

    let height = grid.len();
    let width = grid[0].len();

    loop {
        let mut changed = false;

        for y in 0..height {
            for x in 0..width {
                if grid[y][x].is_obstruction() {
                    continue;
                }

                // boundary constraints
                if y == 0 && !assign_cell_slot(grid, y, x, UP, false, &mut changed) {
                    return false;
                }

                if y + 1 == height && !assign_cell_slot(grid, y, x, DOWN, false, &mut changed) {
                    return false;
                }

                if x == 0 && !assign_cell_slot(grid, y, x, LEFT, false, &mut changed) {
                    return false;
                }

                if x + 1 == width && !assign_cell_slot(grid, y, x, RIGHT, false, &mut changed) {
                    return false;
                }

                // obstructions
                for (dy, dx, dir) in [
                    (-1isize, 0isize, UP),
                    (1, 0, DOWN),
                    (0, 1, RIGHT),
                    (0, -1, LEFT),
                ] {
                    let ny = y as isize + dy;
                    let nx = x as isize + dx;

                    if ny < 0 || nx < 0 || ny >= height as isize || nx >= width as isize {
                        continue;
                    }

                    let (ny, nx) = (ny as usize, nx as usize);

                    if grid[ny][nx].is_obstruction()
                        && !set_edge(grid, y, x, dir, false, &mut changed)
                    {
                        return false;
                    }
                }

                // every trace must have exactly 2 connections
                let cell = grid[y][x];
                let connected = cell.connections();
                let unknown = cell.unknown_connections();

                if connected > 2 || connected + unknown < 2 {
                    return false;
                }

                let forced_value = if connected == 2 {
                    Some(false)
                } else if connected + unknown == 2 {
                    Some(true)
                } else {
                    None
                };

                if let Some(value) = forced_value {
                    for dir in [UP, DOWN, RIGHT, LEFT] {
                        if grid[y][x].slot(dir).is_none()
                            && !set_edge(grid, y, x, dir, value, &mut changed)
                        {
                            return false;
                        }
                    }
                }
            }
        }

        // synchronize all remaining edges
        for y in 0..height {
            for x in 0..width {
                for dir in [DOWN, RIGHT] {
                    let (ny, nx) = match dir {
                        DOWN if y + 1 < height => (y + 1, x),
                        RIGHT if x + 1 < width => (y, x + 1),
                        _ => continue,
                    };

                    let opposite = if dir == DOWN { UP } else { LEFT };

                    let a = grid[y][x].slot(dir);
                    let b = grid[ny][nx].slot(opposite);

                    match (a, b) {
                        (Some(a), Some(b)) if a != b => return false,
                        (Some(v), None) | (None, Some(v)) => {
                            if !set_edge(grid, y, x, dir, v, &mut changed) {
                                return false;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

fn assign_slot(slot: &mut Option<bool>, value: bool, changed: &mut bool) -> bool {
    // we assign slot related to the value and mark changed boolean also

    match *slot {
        Some(existing) => existing == value,
        None => {
            *slot = Some(value);
            *changed = true;
            true
        }
    }
}

fn assign_cell_slot(
    grid: &mut [Vec<Cell>],
    y: usize,
    x: usize,
    direction: usize,
    value: bool,
    changed: &mut bool,
) -> bool {
    // assign slot depending on direction

    let slot = match direction {
        UP => &mut grid[y][x].up,
        DOWN => &mut grid[y][x].down,
        RIGHT => &mut grid[y][x].right,
        LEFT => &mut grid[y][x].left,
        _ => unreachable!(),
    };

    assign_slot(slot, value, changed)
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
        for (input, expect) in [(INPUT, "662985"), (INPUT3, "2663193")] {
            let actual = NinthSolution::part2(input);
            assert_eq!(actual, expect);
        }
    }
}
