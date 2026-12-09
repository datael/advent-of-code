use advent_of_code_2026_lib::Offset;
use std::{collections::HashMap, time::Instant};
use z3::{SatResult, Solver, ast::Real};

type Offset2D = Offset<i64, 2>;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let before = Instant::now();
    let part_1_result = solve_part1(INPUT);
    let after = Instant::now();
    println!("Part 1: {part_1_result:?}");
    println!("Part 1 took: {:?}", after - before);

    let before = Instant::now();
    let part_2_result = solve_part2(INPUT);
    let after = Instant::now();
    println!("Part 2: {part_2_result:?}");
    println!("Part 2 took: {:?}", after - before);
}

fn solve_part1(input: &str) -> Offset2D {
    solve(input, "SHOVEL")
}

fn solve(input: &str, label: &str) -> Offset2D {
    let mut instruction_solver = InstructionSolver::default();
    for line in input.lines() {
        instruction_solver.ingest_line(line);
    }

    if let Some(offset) = instruction_solver.find(label) {
        return offset;
    }

    panic!();
}

#[derive(Default, Debug, Clone)]
struct InstructionSolver<'i> {
    solver: Solver,
    labels: HashMap<&'i str, (Real, Real)>,
}

impl<'i> InstructionSolver<'i> {
    fn get_or_create_coordinate_keys(&mut self, label: &'i str) -> (Real, Real) {
        self.labels
            .entry(label)
            .or_insert_with_key(|label| {
                (
                    Real::new_const(label.to_string() + "_x"),
                    Real::new_const(label.to_string() + "_y"),
                )
            })
            .clone()
    }

    fn ingest_line(&mut self, line: &'i str) {
        let (label, rest) = line.split_once(" is ").unwrap();

        let (px, py) = self.get_or_create_coordinate_keys(label);

        match rest.split_once(' ') {
            Some(("between", rem)) => {
                let (left, right) = rem.split_once(" and ").unwrap();

                let (lx, ly) = self.get_or_create_coordinate_keys(left);
                let (rx, ry) = self.get_or_create_coordinate_keys(right);

                let half = Real::from_rational(1, 2);
                self.solver.assert((&lx * &half + &rx * &half).eq(&px));
                self.solver.assert((&ly * &half + &ry * &half).eq(&py));
            }
            Some(("at", rem)) => {
                let (x, y) = rem.split_once(',').unwrap();
                self.solver
                    .assert(px.eq(Real::from_rational(x.parse().unwrap(), 1)));
                self.solver
                    .assert(py.eq(Real::from_rational(y.parse().unwrap(), 1)));
            }
            _ => {
                let (offset, relative_to) = rest.split_once(" from ").unwrap();
                let (x, y) = offset.split_once(',').unwrap();
                let (ox, oy) = self.get_or_create_coordinate_keys(relative_to);

                self.solver
                    .assert((&ox + Real::from_rational(x.parse().unwrap(), 1)).eq(&px));
                self.solver
                    .assert((&oy + Real::from_rational(y.parse().unwrap(), 1)).eq(&py));
            }
        }
    }

    fn find(&self, label: &'i str) -> Option<Offset2D> {
        if self.solver.check() == SatResult::Sat {
            let model = self.solver.get_model().unwrap();
            let (x, y) = self.labels.get(label)?;
            let x = model.eval(x, true)?;
            let y = model.eval(y, true)?;

            Some(Offset([
                x.as_rational().map(|(num, den)| num / den)?,
                y.as_rational().map(|(num, den)| num / den)?,
            ]))
        } else {
            None
        }
    }
}

fn solve_part2(input: &str) -> Offset2D {
    solve(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [(
            r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#,
            Offset([10185, 13797]),
        )] {
            assert_eq!(solve_part1(input), expected);
        }
    }
}
