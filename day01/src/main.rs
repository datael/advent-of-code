use std::{collections::HashMap, time::Instant};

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
    let mut values_with_counts: Vec<(usize, usize)> = input
        .lines()
        .map(|line| line.parse().unwrap())
        .fold(HashMap::<usize, usize>::new(), |mut counts, next| {
            *counts.entry(next).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .collect();

    values_with_counts.sort_by_key(|(_, count)| *count);
    let [a, b, c] = S::extract_target_values(&values_with_counts);

    a.0 * b.0 * c.0
}

trait Strategy {
    fn extract_target_values(values: &[(usize, usize)]) -> &[(usize, usize); 3];
}

struct Part1Strategy;

impl Strategy for Part1Strategy {
    fn extract_target_values(values: &[(usize, usize)]) -> &[(usize, usize); 3] {
        values.last_chunk::<3>().unwrap()
    }
}

struct Part2Strategy;

impl Strategy for Part2Strategy {
    fn extract_target_values(values: &[(usize, usize)]) -> &[(usize, usize); 3] {
        values.first_chunk::<3>().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_part1() {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        assert_eq!(solve_part1(input), 186276);
    }

    #[test]
    fn test_input_part2() {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        assert_eq!(solve_part2(input), 193050);
    }
}
