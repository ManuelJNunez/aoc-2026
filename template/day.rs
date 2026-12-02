use aoc_2026::{read_input, run};

const DAY: u8 = __DAY__;

fn part1(input: &str) -> u64 {
    let _ = input;
    todo!()
}

fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

fn main() {
    let input = read_input(DAY);
    run("Part 1", || part1(&input));
    run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
