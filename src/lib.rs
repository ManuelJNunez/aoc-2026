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

/// Runs `solve`, then prints the label, how long it took, and the answer.
pub fn run<T: Display>(label: &str, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    println!("{label} ({:.2?}): {answer}", start.elapsed());
}
