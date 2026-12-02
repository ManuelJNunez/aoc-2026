use std::collections::HashMap;

use aoc_2026::{read_input, run};

const DAY: u8 = 1;

fn parse(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn day1(input: &str) -> (u64, u64) {
    let nums = parse(input);
    let mut count : HashMap<u64, u64> = HashMap::new();

    for num in nums {
        *count.entry(num).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = count.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let most_common = sorted.iter().take(3).map(|&(&key, _)| key).product();
    let least_common = sorted.iter().rev().take(3).map(|&(&key, _)| key).product();

    (most_common, least_common)
}

fn main() {
    let input = read_input(DAY);
    run("Day 1", || {
        let (most, least) = day1(&input);
        let s = format!("\n  most common:  {most}\n  least common: {least}");
        s
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    const EXAMPLE: &str = "\
57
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
76
";

    #[test]
    fn part1_example() {
        assert_eq!(day1(EXAMPLE).0, 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(day1(EXAMPLE).1, 193050);
    }
}
