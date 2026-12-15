use std::{collections::HashMap, error::Error, fmt, str::FromStr};

use aoc_2026::{read_input, run};

const DAY: u8 = 7;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl FromStr for Point {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ParseError(s.to_string());

        let (x, y) = s.split_once(',').ok_or_else(invalid)?;
        let x = x.parse().map_err(|_| invalid())?;
        let y = y.parse().map_err(|_| invalid())?;

        Ok(Point { x, y })
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

enum Location {
    At(Point),
    Offset { delta: Point, from: String },
    Between(String, String),
}

type Locations = HashMap<String, Location>;

#[derive(Debug)]
struct ParseError(String);

impl Error for ParseError {}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid button: {:?}", self.0)
    }
}

impl FromStr for Location {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words: Vec<&str> = s.split_whitespace().collect();

        match words[..] {
            ["at", coords] => Ok(Self::At(coords.parse()?)),
            ["between", a, "and", b] => Ok(Self::Between(a.to_string(), b.to_string())),
            [coords, "from", a] => Ok(Self::Offset {
                delta: coords.parse()?,
                from: a.to_string(),
            }),
            _ => Err(ParseError(s.to_string())),
        }
    }
}

fn parse(input: &str) -> Locations {
    input
        .lines()
        .filter_map(|line| {
            let (name, pos) = line.trim().split_once(" is ")?;
            Some((name.to_string(), pos.parse().ok()?))
        })
        .collect()
}

fn get_location(locations: &Locations, current: &str) -> Option<Point> {
    match locations.get(current)? {
        Location::At(p) => Some(*p),
        Location::Offset { delta, from } => {
            let base = get_location(locations, from)?;
            Some(Point {
                x: base.x + delta.x,
                y: base.y + delta.y,
            })
        }
        Location::Between(a, b) => {
            let pa = get_location(locations, a)?;
            let pb = get_location(locations, b)?;

            Some(Point {
                x: (pa.x + pb.x) / 2,
                y: (pa.y + pb.y) / 2,
            })
        }
    }
}

fn part1(locations: &Locations) -> Option<Point> {
    get_location(locations, "SHOVEL")
}

fn part2(locations: &Locations) -> Option<Point> {
    get_location(locations, "X")
}

fn main() {
    let locations = parse(&read_input(DAY));
    run("Part 1", || {
        part1(&locations).expect("Could not find coordinates of SHOVEL")
    });
    run("Part 2", || {
        part2(&locations).expect("Could not find coordinates of X")
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), Some(Point { x: 10185, y: 13797 }));
    }
}
