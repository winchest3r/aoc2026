use std::collections::{HashMap, HashSet};

use crate::{
    aoc2026::Solution,
    utils::{EPSILON, Matrix, Point},
};

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    Direct(Point),
    Shift { from: String, dxdy: Point },
    Between { a: String, b: String },
}

pub struct SeventhSolution;

impl Solution for SeventhSolution {
    fn part1(#[allow(unused)] input: &str) -> String {
        let instructions = parse_input(input);
        let indices: HashMap<String, usize> = instructions
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.clone(), i))
            .collect();
        let mut cache = HashMap::new();
        let res = resolve_position("SHOVEL", &instructions, &indices, &mut cache);
        format!("{},{}", res.x, res.y)
    }

    fn part2(#[allow(unused)] input: &str) -> String {
        // we can't use part 1 solution - we don't know where is X located and its instruction
        // everything related directly or close to it - unknown. So we can't inverse instructions (probably, idk)
        // so, form linear equations where:
        //
        // { A is at x,y -> A = (x,y)
        // { B is dx,dy from A -> B - A = (dx,dy)
        // { C is between A and B -> 2C - A - B = 0
        // and so on.
        //
        // probably simpler solver - gauss method
        //
        // we solve it for x and y independently but equations will be equal - right side different
        //

        let instructions = parse_input(input);
        // get indices related to all possible names
        let names: Vec<String> = all_loc_names(&instructions);
        let indices: HashMap<String, usize> = names
            .iter()
            .enumerate()
            .map(|(i, name)| (name.clone(), i))
            .collect();
        let n = names.len(); // variables

        // build matrices
        let mut mat_x = Vec::new();
        let mut mat_y = Vec::new();
        for (name, ins) in instructions {
            match ins {
                // A = (x,y)
                Instruction::Direct(p) => {
                    let mut row_x = vec![0.0; n + 1];
                    row_x[indices[&name]] += 1.0;
                    row_x[n] = p.x as f64;

                    let mut row_y = vec![0.0; n + 1];
                    row_y[indices[&name]] += 1.0;
                    row_y[n] = p.y as f64;

                    mat_x.push(row_x);
                    mat_y.push(row_y);
                }
                // -A + B = (dx, dy)
                Instruction::Shift { from, dxdy } => {
                    let mut row_x = vec![0.0; n + 1];
                    row_x[indices[&name]] += 1.0; // B
                    row_x[indices[&from]] += -1.0; // A
                    row_x[n] = dxdy.x as f64;

                    let mut row_y = vec![0.0; n + 1];
                    row_y[indices[&name]] += 1.0;
                    row_y[indices[&from]] += -1.0;
                    row_y[n] = dxdy.y as f64;

                    mat_x.push(row_x);
                    mat_y.push(row_y);
                }
                // -A + -B + 2C = 0
                Instruction::Between { a, b } => {
                    let mut row = vec![0.0; n + 1];
                    row[indices[&name]] += 2.0; // C
                    row[indices[&a]] += -1.0;
                    row[indices[&b]] += -1.0;

                    mat_x.push(row.clone());
                    mat_y.push(row);
                }
            }
        }

        // solve and get coordinates
        let x_idx = indices["X"];
        let x = gauss_linear_solver(mat_x, n, x_idx).expect("x coord is not uniquely determined");
        let y = gauss_linear_solver(mat_y, n, x_idx).expect("y coord is not uniquely determined");

        format!("{},{}", x.round(), y.round())
    }
}

fn all_loc_names(instructions: &[(String, Instruction)]) -> Vec<String> {
    let mut names = HashSet::new();
    for (name, ins) in instructions {
        names.insert(name.clone());

        match ins {
            Instruction::Direct(_) => {}
            Instruction::Shift { from, .. } => {
                names.insert(from.clone());
            }
            Instruction::Between { a, b } => {
                names.insert(a.clone());
                names.insert(b.clone());
            }
        }
    }
    names.into_iter().collect()
}

fn gauss_linear_solver(mut matrix: Matrix, vars: usize, target: usize) -> Option<f64> {
    // https://en.wikipedia.org/wiki/Gaussian_elimination
    // https://en.wikipedia.org/wiki/Gaussian_elimination#Finding_the_inverse_of_a_matrix
    // https://en.wikipedia.org/wiki/Gaussian_elimination#Pseudocode
    let rows = matrix.len();
    let mut pivot_row = 0;
    let mut pivots = Vec::new();

    for col in 0..vars {
        if pivot_row == rows {
            break;
        }

        // find best pivot in column
        let mut best = pivot_row;
        for r in pivot_row..rows {
            if matrix[r][col].abs() > matrix[best][col].abs() {
                best = r;
            }
        }
        // no pivot means variable is free
        if matrix[best][col].abs() < EPSILON {
            continue;
        }

        matrix.swap(pivot_row, best);

        // normalize pivot row - pivot must be 1.
        let pivot = matrix[pivot_row][col];
        for c in col..=vars {
            matrix[pivot_row][c] /= pivot;
        }

        // eliminate column from every other row
        let pivot_data = matrix[pivot_row].clone();
        for r in 0..rows {
            if r == pivot_row {
                continue;
            }
            // sub pivot row multiplied by current row's factor (coef)
            let factor = matrix[r][col];
            for c in col..=vars {
                matrix[r][c] -= factor * pivot_data[c];
            }
        }

        pivots.push(col);
        pivot_row += 1;
    }

    // contradictory equations (could be i suppose)
    for row in &matrix {
        let all_zero = row[..vars].iter().all(|v| v.abs() < EPSILON);
        if all_zero && row[vars].abs() >= EPSILON {
            return None;
        }
    }

    // find pivot row for target
    let target_row = pivots.iter().position(|&p| p == target)?;

    // check whether target depends on any free variable
    for col in 0..vars {
        if !pivots.contains(&col) && matrix[target_row][col].abs() >= EPSILON {
            return None;
        }
    }

    Some(matrix[target_row][vars])
}

fn resolve_position(
    sought: &str,
    ins: &[(String, Instruction)],
    indices: &HashMap<String, usize>,
    cache: &mut HashMap<String, Point>,
) -> Point {
    // recursively find sought name's position with memoization

    if let Some(&p) = cache.get(sought) {
        return p;
    }

    let point = match &ins[indices[sought]].1 {
        Instruction::Direct(p) => *p,
        Instruction::Shift { from, dxdy } => {
            let from_p = resolve_position(from, ins, indices, cache);
            Point::new(from_p.x + dxdy.x, from_p.y + dxdy.y)
        }
        Instruction::Between { a, b } => {
            let a_p = resolve_position(a, ins, indices, cache);
            let b_p = resolve_position(b, ins, indices, cache);
            Point::new((a_p.x + b_p.x) / 2, (a_p.y + b_p.y) / 2)
        }
    };

    cache.insert(sought.to_string(), point);
    point
}

fn parse_input(input: &str) -> Vec<(String, Instruction)> {
    let mut results = Vec::new();

    let get_coords = |coords: &str| -> Point {
        let (x, y) = coords
            .split_once(',')
            .map(|s| (s.0.parse::<i64>().unwrap(), s.1.parse::<i64>().unwrap()))
            .unwrap();
        Point::new(x, y)
    };

    for line in input.trim().lines().map(|l| l.trim()) {
        let (loc_name, ins_str) = line.split_once(' ').unwrap();
        if ins_str.starts_with("is a") {
            let (_, coords) = ins_str.rsplit_once(' ').unwrap();
            results.push((
                loc_name.to_string(),
                Instruction::Direct(get_coords(coords)),
            ));
        } else if ins_str.contains("from") {
            let space_idx = ins_str.bytes().position(|b| b == b'f').unwrap() - 1;
            let coords = get_coords(&ins_str[3..space_idx]);
            let (_, from) = ins_str.rsplit_once(' ').unwrap();
            results.push((
                loc_name.to_string(),
                Instruction::Shift {
                    from: from.to_string(),
                    dxdy: coords,
                },
            ));
        } else if ins_str.starts_with("is b") {
            let between = &ins_str[11..];
            let (a, b) = between.split_once(" and ").unwrap();
            results.push((
                loc_name.to_string(),
                Instruction::Between {
                    a: a.to_string(),
                    b: b.to_string(),
                },
            ));
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &'static str = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn day07_part1() {
        let actual = SeventhSolution::part1(INPUT);
        assert_eq!(actual, "10185,13797");
    }
}
