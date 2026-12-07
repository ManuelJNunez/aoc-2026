use aoc_2026::{read_input, run};

const DAY: u8 = 4;

fn min_instructions(code: &str) -> usize {
    for k in 1..=code.len() {
        let mut loc: Vec<Option<u8>> = vec![None; k];
        let mut ok = true;

        for (i, ch) in code.bytes().enumerate() {
            if ch == b'?' {
                continue;
            }

            match loc[i % k] {
                Some(other) if ch != other => {
                    ok = false;
                    break;
                }
                Some(_) => {}
                None => loc[i % k] = Some(ch),
            }
        }

        if ok {
            return k;
        }
    }

    code.len()
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum::<usize>() as u64
}

fn part2(input: &str) -> u64 {
    min_instructions(&input.replace("\n", "")) as u64
}

fn main() {
    let input = read_input(DAY);
    run("Part 1", || part1(&input));
    run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const BARCODES: &[(&str, u64)] = &[
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn part1_example() {
        for (barcode, expected) in BARCODES {
            assert_eq!(part1(barcode), *expected, "barcode: {barcode}");
        }
        assert_eq!(part1(EXAMPLE), 16);
    }

    const EXAMPLE2: &str = "\
rro??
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
?r??v?r
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
