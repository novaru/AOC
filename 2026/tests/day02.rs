use aoc2026::days::day02;

#[test]
fn part1_example() {
    assert_eq!(day02::part1("obbvb").to_string(), "16");
}

#[test]
fn part2_example() {
    assert_eq!(day02::part2("vrvbvg").to_string(), "33");
    assert_eq!(day02::part2("groovyyoyo").to_string(), "55");
    assert_eq!(day02::part2("roygbvroygbvroygbv").to_string(), "103");
}
