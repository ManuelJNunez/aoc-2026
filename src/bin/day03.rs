use aoc_2026::{read_input, run};

const DAY: u8 = 3;

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect()
}

fn part1(input: &str) -> u64 {
    let grid = parse(input);
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    let mut total = 0u64;

    for r in 0..rows {
        for c in 0..cols {
            if !grid[r][c] {
                continue;
            }
            let max_side = (rows - 1 - r).min(cols - 1 - c);
            for k in 1..=max_side {
                if grid[r][c + k] && grid[r + k][c] && grid[r + k][c + k] {
                    total += 1;
                }
            }
        }
    }

    total
}

fn count_squares(grid: &[Vec<bool>], r: usize, c: usize, d: usize) -> u64 {
    let cols = grid[0].len();
    (0..d.min(c + 1))
        .filter(|&t| c + d - t < cols)
        .filter(|&t| grid[r + t][c + d - t] && grid[r + d - t][c - t] && grid[r + d][c + d - 2 * t])
        .count() as u64
}

fn part2(input: &str) -> u64 {
    let grid = parse(input);
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    let mut total = 0u64;

    for r in 0..rows {
        for c in 0..cols {
            if !grid[r][c] {
                continue;
            }
            for k in 1..=(rows - 1 - r).min(cols - 1) {
                total += count_squares(&grid, r, c, k);
            }
        }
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

    const EXAMPLES: &[(&str, u64)] = &[
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
        (".....\n.....\n.##..\n.##..\n.....\n", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
        ("#..#\n.##.\n.##.\n#..#\n", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
        (
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            2,
        ),
        (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
        ("#####\n#####\n#####\n#####\n#####\n", 30),
    ];

    #[test]
    fn part1_example() {
        for (map, expected) in EXAMPLES {
            assert_eq!(part1(map), *expected, "map:\n{map}");
        }
    }

    const EXAMPLES2: &[(&str, u64)] = &[
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#...\n....#\n.....\n#....\n...#.\n", 1),
        ("..#..\n.....\n#...#\n.....\n..#..\n", 1),
        (
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
            1,
        ),
        (
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            6,
        ),
        (
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
            6,
        ),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5),
        (
            "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
            196,
        ),
    ];

    #[test]
    fn part2_example() {
        for (map, expected) in EXAMPLES2 {
            assert_eq!(part2(map), *expected, "map:\n{map}");
        }
    }
}
