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
    input.lines().map(find_shortest_sequence_length).sum()
}

fn find_shortest_sequence_length(line: &str) -> usize {
    if line.is_empty() {
        return 0;
    }

    for n in 1..=line.len() {
        let pattern: String = (0..n)
            .map(|i| find_fixed_char(line, n, i).unwrap_or('?'))
            .collect();

        if matches(line, &pattern) {
            return n;
        }
    }

    panic!("pattern not found");
}

fn find_fixed_char(line: &str, pattern_len: usize, index: usize) -> Option<char> {
    assert!(index < pattern_len);

    let mut index = index;
    while index < line.len() {
        if let Some(c) = line.chars().nth(index)
            && c != '?'
        {
            return Some(c);
        }

        index += pattern_len;
    }

    None
}

#[must_use]
fn matches(line: &str, pattern: &str) -> bool {
    if line.len() < pattern.len() {
        return false;
    }

    let mut line = line;
    while !line.is_empty() {
        let pattern_clamped = &pattern[..line.len().min(pattern.len())];
        let line_clamped = &line[0..pattern.len().min(line.len())];

        if !line_clamped
            .chars()
            .zip(pattern_clamped.chars())
            .all(|(l, p)| l == '?' || l == p)
        {
            return false;
        }

        line = &line[pattern.len().min(line.len())..];
    }

    true
}

fn solve_part2(input: &str) -> usize {
    solve_part1(&input.lines().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            (
                r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#,
                16,
            ),
        ] {
            assert_eq!(solve_part1(input), expected);
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [(
            r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#,
            16,
        )] {
            assert_eq!(solve_part2(input), expected);
        }
    }
}
