//! Shared helpers for the daily solutions in `src/bin/`.

use std::fmt::Display;
use std::fs;
use std::time::Instant;

/// Reads `input/dayNN.txt` from the project root, whatever directory you run from.
pub fn read_input(day: u8) -> String {
    let path = format!("{}/input/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("cannot read {path}: {e}\nPaste your puzzle input into that file.")
    })
}

/// Runs one part, then prints its answer and how long it took.
pub fn run<T: Display>(part: u8, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    println!("Part {part}: {answer}  ({:.2?})", start.elapsed());
}
