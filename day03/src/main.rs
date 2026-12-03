use advent_of_code_2026_lib::{Grid, Offset};
use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let before = Instant::now();
    let part_1_result = solve_part1(INPUT);
    let after = Instant::now();
    println!("Part 1: {part_1_result}");
    println!("Part 1 took: {:?}", after - before);

    let before = Instant::now();
    let part_2_result = solve_part2(INPUT);
    let after = Instant::now();
    println!("Part 2: {part_2_result}");
    println!("Part 2 took: {:?}", after - before);
}

fn solve_part1(input: &str) -> usize {
    solve::<Part1Strategy>(input)
}

fn solve_part2(input: &str) -> usize {
    solve::<Part2Strategy>(input)
}

fn solve<S: Strategy>(input: &str) -> usize {
    let grid = Grid::<Cell>::from(input.lines());

    let mut num_squares_found = 0;

    for top_left_corner in grid.iter_offsets() {
        if *grid.get_tile_at_unchecked(top_left_corner) != Cell::Tree {
            continue;
        }

        num_squares_found += S::get_possible_squares(&top_left_corner, &grid)
            .filter(|other_corners| {
                other_corners
                    .iter()
                    .all(|offset| grid.get_tile_at(top_left_corner + offset) == Some(&Cell::Tree))
            })
            .count();

        // for x in 1..(grid.width - top_left.x()) {
        //     if [Offset([x, 0]), Offset([0, -x]), Offset([x, -x])]
        //         .iter()
        //         .all(|offset| grid.get_tile_at(top_left + offset) == Some(&Cell::Tree))
        //     {
        //         num_squares_found += 1;
        //     }
        // }
    }

    num_squares_found
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Ground,
    Tree,
}

impl From<&Cell> for char {
    fn from(value: &Cell) -> Self {
        match value {
            Cell::Ground => '.',
            Cell::Tree => '#',
        }
    }
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Cell::Ground,
            '#' => Cell::Tree,
            _ => panic!(),
        }
    }
}

trait Strategy {
    fn get_possible_squares(
        top_left_corner: &Offset<isize, 2>,
        grid: &Grid<Cell>,
    ) -> impl Iterator<Item = [Offset<isize, 2>; 3]>;
}

struct Part1Strategy;

impl Strategy for Part1Strategy {
    fn get_possible_squares(
        top_left_corner: &Offset<isize, 2>,
        grid: &Grid<Cell>,
    ) -> impl Iterator<Item = [Offset<isize, 2>; 3]> {
        (1..(grid.width - top_left_corner.x())).map(|square_edge_length| {
            [
                Offset([square_edge_length, 0]),
                Offset([0, -square_edge_length]),
                Offset([square_edge_length, -square_edge_length]),
            ]
        })
    }
}

struct Part2Strategy;

impl Strategy for Part2Strategy {
    fn get_possible_squares(
        top_left_corner: &Offset<isize, 2>,
        grid: &Grid<Cell>,
    ) -> impl Iterator<Item = [Offset<isize, 2>; 3]> {
        (1..(grid.width - top_left_corner.x()))
            .flat_map(|dx| (0..(grid.height + top_left_corner.y())).map(move |dy| (dx, dy)))
            .map(|(dx, dy)| {
                [
                    Offset([dx, -dy]),
                    Offset([dx - dy, -dx - dy]),
                    Offset([-dy, -dx]),
                ]
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [
            (
                r#"#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#".#..#
.....
.....
.#..#
....."#,
                1,
            ),
            (
                r#".....
.....
.##..
.##..
....."#,
                1,
            ),
            (
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
                1,
            ),
            (
                r#"#..#
.##.
.##.
#..#"#,
                2,
            ),
            (
                r#"#...#
.....
..#.#
.....
#.#.#"#,
                2,
            ),
            (
                r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
                2,
            ),
            (
                r#".##..
.##.#
.....
#.##.
..##."#,
                2,
            ),
            (
                r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
                5,
            ),
            (
                r#"#####
#####
#####
#####
#####"#,
                30,
            ),
        ] {
            assert_eq!(solve_part1(input), expected);
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [
            (
                r#"#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#".#...
....#
.....
#....
...#."#,
                1,
            ),
            (
                r#"..#..
.....
#...#
.....
..#.."#,
                1,
            ),
            (
                r#"....#..
.......
#......
.......
......#
.......
..#...."#,
                1,
            ),
            (
                r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
                6,
            ),
            (
                r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
                6,
            ),
            (
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
                5,
            ),
            (
                r#"#######
#######
#######
#######
#######
#######
#######"#,
                196,
            ),
        ] {
            assert_eq!(solve_part2(input), expected);
            dbg!(input);
        }
    }
}
