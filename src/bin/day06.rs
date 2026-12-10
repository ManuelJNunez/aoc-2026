use std::collections::{HashMap, HashSet};
use std::{error::Error, fmt};

use aoc_2026::{read_input, run};

const DAY: u8 = 6;

type Graph = HashMap<usize, HashSet<usize>>;

#[derive(Debug)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid input: {:?}", self.0)
    }
}

impl Error for ParseError {}

fn parse(input: &str) -> Result<Graph, ParseError> {
    let mut adj = Graph::new();

    for line in input.lines() {
        let (first, second) = line
            .split_once('-')
            .ok_or_else(|| ParseError(line.to_string()))?;
        let first_no: usize = first.parse().map_err(|_| ParseError(line.to_string()))?;

        for number in second.split(',') {
            let second_no: usize = number.parse().map_err(|_| ParseError(line.to_string()))?;

            adj.entry(first_no).or_default().insert(second_no);
            adj.entry(second_no).or_default().insert(first_no);
        }
    }

    Ok(adj)
}

#[derive(Debug, PartialEq)]
enum GridError {
    NoCorner,
    BorderStuck(usize),
    NotSquare { rows: usize, cols: usize },
    Incomplete { placed: usize, total: usize },
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GridError::NoCorner => write!(f, "no light with exactly 2 wires to start from"),
            GridError::BorderStuck(id) => {
                write!(f, "could not follow the border past light {id}")
            }
            GridError::NotSquare { rows, cols } => {
                write!(f, "grid is {rows} rows by {cols} columns, expected a square")
            }
            GridError::Incomplete { placed, total } => {
                write!(f, "placed {placed} of {total} lights in the grid")
            }
        }
    }
}

impl Error for GridError {}

fn build_grid(adj: &Graph) -> Result<Vec<Vec<usize>>, GridError> {
    let corner = adj
        .iter()
        .filter(|(_, next)| next.len() == 2)
        .map(|(&id, _)| id)
        .min()
        .ok_or(GridError::NoCorner)?;

    let mut prev = corner;
    let mut cur = adj[&corner]
        .iter()
        .copied()
        .min()
        .ok_or(GridError::BorderStuck(corner))?;
    let mut top = vec![corner, cur];
    while adj[&cur].len() != 2 {
        let next = adj[&cur]
            .iter()
            .copied()
            .find(|&n| n != prev && adj[&n].len() < 4)
            .ok_or(GridError::BorderStuck(cur))?;
        top.push(next);
        prev = cur;
        cur = next;
    }

    let next_row = |row: &[usize], placed: &HashSet<usize>| -> Option<Vec<usize>> {
        row.iter()
            .map(|id| adj[id].iter().copied().find(|n| !placed.contains(n)))
            .collect()
    };

    let mut placed: HashSet<usize> = top.iter().copied().collect();
    let mut grid = vec![top];
    while let Some(below) = grid.last().and_then(|row| next_row(row, &placed)) {
        placed.extend(&below);
        grid.push(below);
    }

    let (rows, cols) = (grid.len(), grid[0].len());
    if rows != cols {
        return Err(GridError::NotSquare { rows, cols });
    }
    if placed.len() != adj.len() {
        return Err(GridError::Incomplete {
            placed: placed.len(),
            total: adj.len(),
        });
    }

    Ok(grid)
}

fn part1(adj: &Graph) -> Result<usize, GridError> {
    let grid = build_grid(adj)?;
    let mid = grid.len() / 2;
    Ok(grid[mid][mid])
}

fn part2(adj: &Graph) -> u32 {
    let _ = adj;
    todo!()
}

fn main() {
    let adj = parse(&read_input(DAY)).expect("Failed to parse input");
    run("Part 1", || part1(&adj).expect("Failed to build grid"));
    run("Part 2", || part2(&adj));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    fn example_graph() -> Graph {
        parse(EXAMPLE).expect("Failed to parse example")
    }

    #[test]
    fn parse_rejects_line_without_dash() {
        assert!(parse("7,8").is_err());
    }

    #[test]
    fn parse_rejects_bad_number() {
        assert!(parse("7-x").is_err());
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example_graph()), Ok(6));
    }

    #[test]
    fn build_grid_is_square_and_unique() {
        let grid = build_grid(&example_graph()).expect("Failed to build grid");
        assert_eq!(grid.len(), 3);
        assert!(grid.iter().all(|row| row.len() == 3));
        let ids: HashSet<usize> = grid.iter().flatten().copied().collect();
        assert_eq!(ids.len(), 9);
    }

    #[test]
    fn build_grid_without_corner_fails() {
        assert_eq!(build_grid(&Graph::new()), Err(GridError::NoCorner));
    }

    #[test]
    #[ignore = "part 2 not unlocked yet"]
    fn part2_example() {
        assert_eq!(part2(&example_graph()), 0);
    }
}
