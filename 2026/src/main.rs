use aoc2026::solve;
use aoc2026::days;

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .expect("usage: cargo run --release -- <day>")
        .parse()
        .expect("day must be a number");

    match day {
        1 => solve(day, days::day01::part1, days::day01::part2),
        other => panic!("day {other} not implemented yet"),
    }
}
