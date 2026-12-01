pub fn part1(input: &str) -> impl std::fmt::Display {
    let freq = input.lines().fold(
        std::collections::HashMap::<i32, i32>::new(),
        |mut map, line| {
            *map.entry(line.parse().unwrap()).or_insert(0) += 1;
            map
        },
    );
    let mut vec: Vec<_> = freq.into_iter().collect();
    vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    vec.iter().take(3).fold(1, |acc, n| acc * n.0)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let freq = input.lines().fold(
        std::collections::HashMap::<i32, i32>::new(),
        |mut map, line| {
            *map.entry(line.parse().unwrap()).or_insert(0) += 1;
            map
        },
    );
    let mut vec: Vec<_> = freq.into_iter().collect();
    vec.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    vec.iter().take(3).fold(1, |acc, n| acc * n.0)
}
