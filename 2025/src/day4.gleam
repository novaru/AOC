import gleam/int
import gleam/io
import utils

pub fn solution() {
  // Read input file
  let lines = utils.read_lines(4)
  
  // Part 1
  let part1 = part1(lines)
  io.println("Day 4 - Part 1: " <> int.to_string(part1))
  
  // Part 2
  let part2 = part2(lines)
  io.println("Day 4 - Part 2: " <> int.to_string(part2))
}

pub fn part1(lines: List(String)) -> Int {
  // [TODO]: Implement part 1
  0
}

pub fn part2(lines: List(String)) -> Int {
  // [TODO]: Implement part 2
  0
}
