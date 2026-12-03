# AoC 2026 (Rust)

## Layout

```
src/main.rs        # CLI dispatcher: cargo run --release -- <day>
src/lib.rs         # input loading + solve helper
src/days/dayNN.rs  # one module per day
tests/dayNN.rs     # example-based tests
inputs/dayNN.txt   # puzzle input (one per day)
```

## Workflow per day

1. Grab input from <https://adventofcode.com/2026/day/N/input> and save it as `inputs/dayNN.txt`.
2. Copy `src/days/day01.rs` to `src/days/dayNN.rs`, add `pub mod dayNN;` to `src/days/mod.rs`.
3. Write `part1` / `part2`, paste the example into `tests/dayNN.rs`.
4. Wire the day into the `match` in `src/main.rs`.
5. Run:

```sh
cargo run --release -- 1   # solve day 1
cargo test                 # run all example tests
```
