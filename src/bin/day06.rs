use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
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

fn calculate_dist(adj: &Graph, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut q = VecDeque::from([start]);

    while let Some(cur) = q.pop_front() {
        let next_dist = dist[&cur] + 1;

        for &next in adj.get(&cur).into_iter().flatten() {
            if let Entry::Vacant(slot) = dist.entry(next) {
                slot.insert(next_dist);
                q.push_back(next);
            }
        }
    }

    dist
}

fn part1(adj: &Graph) -> Option<usize> {
    let corners: Vec<usize> = adj
        .iter()
        .filter(|(_, val)| val.len() == 2)
        .map(|(&key, _)| key)
        .collect();

    let dists: Vec<HashMap<usize, usize>> =
        corners.iter().map(|&c| calculate_dist(adj, c)).collect();

    adj.keys()
        .copied()
        .find(|id| dists.iter().all(|d| d.get(id) == dists[0].get(id)))
}

fn part2(adj: &Graph) -> u32 {
    let _ = adj;
    todo!()
}

fn main() {
    let adj = parse(&read_input(DAY)).expect("Failed to parse input");
    run("Part 1", || part1(&adj).expect("Could not find center"));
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
        assert_eq!(part1(&example_graph()), 6);
    }

    #[test]
    #[ignore = "part 2 not unlocked yet"]
    fn part2_example() {
        assert_eq!(part2(&example_graph()), 0);
    }
}
