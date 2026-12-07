use aoc_2026::{read_input, run};

const DAY: u8 = 2;
const COLORS: &[u8; 6] = b"roygbv";

fn part1(input: &str) -> u64 {
    let color = |ch: u8| COLORS.iter().position(|c| *c == ch).map(|i| i as u64);
    let mut total = 0u64;
    let mut cur = 0u64;

    for target in input.bytes().filter_map(color) {
        total += (target + 5 - cur) % 6 + 1;
        cur = target;
    }

    total
}

fn part2(input: &str) -> u64 {
    let mut count = [0u32; 6];

    for ch in input.bytes() {
        if let Some(i) = COLORS.iter().position(|c| *c == ch) {
            count[i] += 1;
        }
    }

    let mut total = 0u64;
    let mut cur = 0usize;

    while let Some(back) = (0..6).find(|&back| count[(cur + 6 - back) % 6] > 0) {
        cur = (cur + 6 - back) % 6;
        count[cur] -= 1;
        total += 6 - back as u64;
    }

    total
}

fn main() {
    let input = read_input(DAY);
    run("Part 1", || part1(&input));
    run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
