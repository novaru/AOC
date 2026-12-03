use std::fmt::Display;
use std::path::Path;

pub mod days;

/// Read the input for the given day from `inputs/dayNN.txt`.
pub fn input(day: u32) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

pub fn solve<P1, P2>(day: u32, part1: impl FnOnce(&str) -> P1, part2: impl FnOnce(&str) -> P2)
where
    P1: Display,
    P2: Display,
{
    let input = input(day);
    println!("=== Day {day:02} ===");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}
