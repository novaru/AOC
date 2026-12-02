const COLORS: &[u8; 6] = b"roygbv";

pub fn part1(input: &str) -> impl std::fmt::Display {
    input
        .trim()
        .bytes()
        .fold((0u32, 0usize), |(total, pos), b| {
            let target = COLORS.iter().position(|&c| c == b).unwrap();
            let d = (target + 5 - pos) % 6 + 1;
            (total + d as u32, target)
        })
        .0
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let mut counts = [0u32; 6];
    for b in input.trim().bytes() {
        let i = COLORS.iter().position(|&c| c == b).unwrap();
        counts[i] += 1;
    }

    let mut pos = 0usize;
    let mut total = 0u32;
    for _ in 0..counts.iter().sum::<u32>() {
        // Try the longest distance first
        for d in (1..=6).rev() {
            let target = (pos + d) % 6;
            if counts[target] > 0 {
                counts[target] -= 1;
                total += d as u32;
                pos = target;
                break;
            }
        }
    }
    total
}
