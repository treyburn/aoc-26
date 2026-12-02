use std::{cmp::Reverse, collections::HashMap, env};

const INPUT: &str = include_str!("../../inputs/day-01.txt");

fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

fn map_as_frequency(input: &str) -> Vec<(i64, i32)> {
    let input = parse(input);
    let counts = input.into_iter().fold(HashMap::new(), |mut acc, value| {
        *acc.entry(value).or_insert(0) += 1;
        acc
    });

    let entries: Vec<(i64, i32)> = counts.into_iter().collect();
    entries
}

fn accumulate(input: Vec<(i64, i32)>) -> i64 {
    let top: Vec<i64> = input.into_iter().take(3).map(|entry| entry.0).collect();

    let output: i64 = top.into_iter().fold(1, |mut acc, key| {
        acc *= key;
        acc
    });
    output
}

fn part1(input: &str) -> i64 {
    let mut entries = map_as_frequency(input);

    entries.sort_by_key(|entry| Reverse(entry.1));

    let output = accumulate(entries);
    output
}

fn part2(input: &str) -> i64 {
    let mut entries = map_as_frequency(input);

    entries.sort_by_key(|entry| entry.1);

    let output = accumulate(entries);
    output
}

fn main() {
    match env::args().nth(1).as_deref() {
        Some("1") => println!("{}", part1(INPUT)),
        Some("2") => println!("{}", part2(INPUT)),
        _ => {
            println!("part 1: {}", part1(INPUT));
            println!("part 2: {}", part2(INPUT));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
57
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
76
";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 186276);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 193050);
    }
}
