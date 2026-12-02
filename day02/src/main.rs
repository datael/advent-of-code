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
    let line = input.lines().next().unwrap();

    let mut sum = 0usize;
    let mut current = 'r';
    for next in line.chars() {
        sum += usize::from(get_distance(current, next));
        current = next;
    }

    sum
}

const fn get_distance(current: char, next: char) -> u8 {
    let current = c_to_i(current);
    let next = c_to_i(next);

    if current == next {
        6
    } else if current < next {
        next - current
    } else {
        6 - (current - next)
    }
}

const fn c_to_i(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        _ => 5,
    }
}

fn solve_part2(input: &str) -> usize {
    let line = input.lines().next().unwrap();

    let mut counts = [0usize; 6];
    for c in line.chars() {
        counts[usize::from(c_to_i(c))] += 1;
    }

    let best_ordered_chars = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut counts = [
        counts[usize::from(c_to_i('r'))],
        counts[usize::from(c_to_i('v'))],
        counts[usize::from(c_to_i('b'))],
        counts[usize::from(c_to_i('g'))],
        counts[usize::from(c_to_i('y'))],
        counts[usize::from(c_to_i('o'))],
    ];

    let mut index = 0;
    let mut next_index = 0;
    let mut total_distance = 0;

    'outer: loop {
        total_distance += counts[index] * 6;

        loop {
            next_index += 1;

            if next_index >= 6 {
                break 'outer;
            }

            if counts[next_index] > 0 {
                let from = best_ordered_chars[index];
                let to = best_ordered_chars[next_index];
                let distance = get_distance(from, to);

                total_distance += usize::from(distance);

                counts[next_index] -= 1;
                index = next_index;
                break;
            }
        }
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            assert_eq!(solve_part1(input), expected);
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(solve_part2(input), expected);
        }
    }
}
