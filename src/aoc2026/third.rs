use std::collections::HashSet;

use crate::{aoc2026::Solution, utils::Point};

pub struct ThirdSolution;

impl Solution for ThirdSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let (grid, sizes) = get_grid(input);
        get_squares(&grid, sizes).to_string()
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        let (grid, _) = get_grid(input);
        get_squares_rotated(&grid).to_string()
    }
}

fn get_grid(input: &str) -> (HashSet<Point>, Point) {
    let mut grid: HashSet<Point> = HashSet::new();
    let mut size_x = 0;
    let mut size_y = 0;
    for (y, line) in input.trim().lines().enumerate() {
        for (x, c) in line.trim().bytes().enumerate() {
            if c == b'#' {
                grid.insert(Point::new(x as i64, y as i64));
            }
            size_x = size_x.max(x + 1);
        }
        size_y = size_y.max(y + 1);
    }
    (grid, Point::new(size_x as i64, size_y as i64))
}

fn get_squares(grid: &HashSet<Point>, sizes: Point) -> i64 {
    let mut squares = 0;

    for &p in grid.iter() {
        for dx in 1..(sizes.x - p.x) {
            // right
            let b = Point::new(p.x + dx, p.y);
            // bottom
            let c = Point::new(p.x, p.y + dx);
            // diagonal
            let d = Point::new(p.x + dx, p.y + dx);
            // must contain all points
            if !grid.contains(&b) || !grid.contains(&c) || !grid.contains(&d) {
                continue;
            }
            squares += 1;
        }
    }

    squares
}

fn get_squares_rotated(grid: &HashSet<Point>) -> i64 {
    // get all points and check all pairs
    // for pair with A, B
    // (dx, dy) = (Bx - Ax, By - Ay)
    // then we check upper part of this side
    // and bottom
    // rotating with -90 and +90 (using sign and dx, dy)

    let points: Vec<Point> = grid.iter().copied().collect();
    let mut squares = 0;

    // (O(n^2)) but input data just hundred-somthing by hunder-something
    // and quite sparse
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let a = points[i];
            let b = points[j];

            let dx = b.x - a.x;
            let dy = b.y - a.y;

            // rotate by +90 and -90 degrees
            for sign in [-1, 1] {
                let rx = -sign * dy;
                let ry = sign * dx;

                let c = Point::new(a.x + rx, a.y + ry);
                let d = Point::new(b.x + rx, b.y + ry);

                if grid.contains(&c) && grid.contains(&d) {
                    squares += 1;
                }
            }
        }
    }

    // we generate squares from all points so need to divide by 4
    squares / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &'static str = r"#.###
.##.#
##.##
.#.#.
.##.#
";
    const INPUT2: &'static str = r".....
.....
.##..
.##..
.....
";
    const INPUT3: &'static str = r"#..#
.##.
.##.
#..#
";
    const INPUT4: &'static str = r".##..
.##.#
.....
#.##.
..##.
";
    const INPUT5: &'static str = r"#.#.#
.....
#.#.#
.....
#.#.#
";
    const INPUT6: &'static str = r"#####
#####
#####
#####
#####
";

    const INPUT7: &'static str = r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
    const INPUT8: &'static str = r".#...
....#
.....
#....
...#.
";
    const INPUT9: &'static str = r"....#..
.......
#......
.......
......#
.......
..#....
";
    const INPUT10: &'static str = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
    const INPUT11: &'static str = r"#.###
.##.#
##.##
.#.#.
.##.#
";
    const INPUT12: &'static str = r"#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn day03_part1() {
        for (input, expect) in [
            (INPUT1, "1"),
            (INPUT2, "1"),
            (INPUT3, "2"),
            (INPUT4, "2"),
            (INPUT5, "5"),
            (INPUT6, "30"),
        ] {
            let actual = ThirdSolution::part1(input);
            assert_eq!(actual, expect);
        }
    }

    #[test]
    fn day03_part2() {
        for (input, expect) in [
            (INPUT7, "6"),
            (INPUT8, "1"),
            (INPUT9, "1"),
            (INPUT10, "6"),
            (INPUT11, "5"),
            (INPUT12, "196"),
        ] {
            let actual = ThirdSolution::part2(input);
            assert_eq!(actual, expect);
        }
    }
}
