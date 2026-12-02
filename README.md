# Advent of Code 2026

One binary per day in `src/bin/dayNN.rs`; shared helpers in `src/lib.rs`.

## Start a day

```sh
./new-day.sh 2                 # creates src/bin/day02.rs and input/day02.txt
```

Paste your puzzle input into `input/day02.txt` and the example into the
`EXAMPLE` constant in the test module.

## Run

```sh
cargo test --bin day02         # check against the example
cargo run --release --bin day02
```

`input/` is git-ignored: Advent of Code asks people not to publish their inputs.
