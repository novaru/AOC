use aoc2026::days::day01;

const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

#[test]
fn part1_example() {
    assert_eq!(day01::part1(INPUT).to_string(), "186276");
}

#[test]
fn part2_example() {
    assert_eq!(day01::part2(INPUT).to_string(), "193050");
}
