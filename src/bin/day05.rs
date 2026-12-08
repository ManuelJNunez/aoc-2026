use std::collections::HashSet;
use std::str::FromStr;
use std::{error::Error, fmt};

use aoc_2026::{read_input, run};

const DAY: u8 = 5;

#[derive(Debug)]
enum Button {
    Append(String),
    Mult(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

#[derive(Debug)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid button: {:?}", self.0)
    }
}

impl Error for ParseError {}

impl FromStr for Button {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .trim()
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(|| ParseError(s.to_string()))?;

        let num = |t: &str| {
            t.trim()
                .parse::<u64>()
                .map_err(|e| ParseError(e.to_string()))
        };

        match inner {
            "oct" => Ok(Self::Oct),
            "bksp" => Ok(Self::Bksp),
            t if t.starts_with('*') => Ok(Self::Mult(num(&t[1..])?)),
            t if t.starts_with('/') => Ok(Self::Div(num(&t[1..])?)),
            t => match t.split_once("->") {
                Some((a, b)) => Ok(Self::Replace(a.to_string(), b.to_string())),
                None => Ok(Self::Append(t.to_string())),
            },
        }
    }
}

impl Button {
    fn press(&self, v: u64) -> Option<u64> {
        match self {
            Self::Append(a) if v == 0 => a.parse().ok(),
            Self::Append(a) => format!("{v}{a}").parse().ok(),
            Self::Mult(a) => v.checked_mul(*a),
            Self::Div(a) => v.checked_div(*a),
            Self::Replace(a, b) => v.to_string().replace(a, b).parse().ok(),
            Self::Oct => format!("{v:o}").parse().ok(),
            Self::Bksp => Some(v / 10),
        }
    }
}

fn bfs(buttons: &[Button], presses: Option<usize>, limit: Option<u64>) -> HashSet<u64> {
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];
    let mut round = 0;

    while !frontier.is_empty() && presses.is_none_or(|l| round < l) {
        round += 1;
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let Some(n) = b.press(v) else { continue };

                if limit.is_some_and(|l| n > l) {
                    continue;
                }

                if seen.insert(n) {
                    next.push(n);
                }
            }
        }

        frontier = next;
    }

    seen
}

fn parse(input: &str) -> Result<Vec<Button>, ParseError> {
    input
        .split(' ')
        .filter(|t| !t.is_empty())
        .map(str::parse)
        .collect()
}

fn part1(buttons: &[Button]) -> u64 {
    bfs(buttons, Some(3), None).iter().sum()
}

fn part2(buttons: &[Button]) -> u64 {
    bfs(buttons, None, Some(9999)).iter().sum()
}

fn main() {
    let input = read_input(DAY);
    let buttons = parse(&input).expect("Failed to parse input");
    run("Part 1", || part1(&buttons));
    run("Part 2", || part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn parse_example() {
        use Button::*;
        let buttons = parse(EXAMPLE).unwrap();
        assert!(
            matches!(
                buttons.as_slice(),
                [Append(a), Mult(9), Div(2), Replace(x, y), Oct, Bksp]
                    if a == "9" && x == "1" && y == "9"
            ),
            "got {buttons:?}"
        );
    }

    #[test]
    fn parse_rejects_malformed_buttons() {
        assert!(parse("[9] *9").is_err(), "missing brackets");
        assert!(parse("[*x]").is_err(), "non-numeric multiplier");
        assert!(parse("[/]").is_err(), "missing divisor");
    }

    #[test]
    fn part1_example() {
        let buttons = parse(EXAMPLE).unwrap();
        assert_eq!(part1(&buttons), 4268);
    }

    #[test]
    fn part2_example() {
        let buttons = parse(EXAMPLE).unwrap();
        assert_eq!(part2(&buttons), 35332647);
    }
}
