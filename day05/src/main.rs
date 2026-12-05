use std::{collections::HashSet, time::Instant};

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
    let ops = build_ops(input);

    let mut found = HashSet::new();

    for i in ops.iter() {
        for j in ops.iter() {
            for k in ops.iter() {
                found.insert(k.apply(j.apply(i.apply(0))));
            }
        }
    }

    found.iter().sum()
}

fn build_ops(input: &str) -> Vec<Op> {
    input.split_whitespace().map(Op::from).collect()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Op {
    Concatenate(u8),
    Multiply(u8),
    Divide(u8),
    Remap { from: u8, to: u8 },
    ToOctal,
    Backspace,
}

impl From<&str> for Op {
    fn from(value: &str) -> Self {
        match value.as_bytes() {
            [b'[', n, b']'] => Self::Concatenate(n - b'0'),
            [b'[', b'*', n, b']'] => Self::Multiply(n - b'0'),
            [b'[', b'/', n, b']'] => Self::Divide(n - b'0'),
            [b'[', from, b'-', b'>', to, b']'] => Self::Remap {
                from: from - b'0',
                to: to - b'0',
            },
            b"[oct]" => Self::ToOctal,
            b"[bksp]" => Self::Backspace,
            _ => panic!("unexpected input {value}"),
        }
    }
}

impl Op {
    const fn apply(self, num: usize) -> usize {
        match self {
            Self::Concatenate(n) => (num * 10) + n as usize,
            Self::Multiply(n) => num * n as usize,
            Self::Divide(n) => num / n as usize,
            Self::Remap { from, to } => remap(num, from, to),
            Self::ToOctal => to_octal_in_decimal_positions(num),
            Self::Backspace => Self::Divide(10).apply(num),
        }
    }
}

const fn remap(input: usize, from: u8, to: u8) -> usize {
    if input == 0 && from == 0 {
        return to as usize;
    }

    let mut column = 1;
    let mut n = input;
    while n >= 10 {
        n /= 10;
        column *= 10;
    }

    let mut res = 0;
    while column >= 1 {
        let digit = (input / column) % 10;
        res += column
            * if digit == from as usize {
                to as usize
            } else {
                digit
            };
        column /= 10;
    }

    res
}

const fn to_octal_in_decimal_positions(input: usize) -> usize {
    if input == 0 {
        return 0;
    }

    let mut column = 1;
    let mut n = input;

    let mut res = 0;
    while n > 0 {
        res += column * (n % 8);
        column *= 10;
        n /= 8;
    }

    res
}

fn solve_part2(input: &str) -> usize {
    let ops = build_ops(input);

    let mut found = HashSet::with_capacity(10_000 * ops.len());

    let mut to_try = Vec::with_capacity(10_000 * ops.len());
    for op in ops.iter() {
        to_try.push((0, op));
    }

    while let Some((initial, operator)) = to_try.pop() {
        let result = operator.apply(initial);
        if result > 9999 {
            continue;
        }

        if found.insert(result) {
            for op in ops.iter() {
                to_try.push((result, op));
            }
        }
    }

    found.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_ops() {
        assert_eq!(
            build_ops("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            [
                Op::Concatenate(9),
                Op::Multiply(9),
                Op::Divide(2),
                Op::Remap { from: 1, to: 9 },
                Op::ToOctal,
                Op::Backspace
            ]
        );
    }

    #[test]
    fn test_ops() {
        for (initial, operator, expected) in [
            (0, Op::Concatenate(0), 0),
            (0, Op::Concatenate(1), 1),
            (1, Op::Concatenate(0), 10),
            (2, Op::Concatenate(3), 23),
            (0, Op::Multiply(0), 0),
            (1, Op::Multiply(0), 0),
            (0, Op::Multiply(1), 0),
            (2, Op::Multiply(2), 4),
            (9, Op::Multiply(9), 81),
            (0, Op::Divide(1), 0),
            (9, Op::Divide(9), 1),
            (2, Op::Divide(3), 0),
            (12, Op::Divide(3), 4),
            (13, Op::Divide(3), 4),
            (0, Op::Remap { from: 0, to: 0 }, 0),
            (0, Op::Remap { from: 0, to: 3 }, 3),
            (1, Op::Remap { from: 0, to: 3 }, 1),
            (101, Op::Remap { from: 1, to: 8 }, 808),
            (101, Op::Remap { from: 1, to: 1 }, 101),
            (87381, Op::Remap { from: 8, to: 2 }, 27321),
            (0, Op::ToOctal, 0),
            (1, Op::ToOctal, 1),
            (9, Op::ToOctal, 11),
            (123, Op::ToOctal, 173),
            (173, Op::ToOctal, 255),
            (0, Op::Backspace, 0),
            (1, Op::Backspace, 0),
            (11, Op::Backspace, 1),
            (738, Op::Backspace, 73),
        ] {
            assert_eq!(operator.apply(initial), expected);
        }
    }

    #[test]
    fn test_part1() {
        for (input, expected) in [("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)] {
            assert_eq!(solve_part1(input), expected);
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)] {
            assert_eq!(solve_part2(input), expected);
        }
    }
}
