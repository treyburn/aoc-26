//! Advent of Code 2026, day-01.
use std::{cmp::Reverse, collections::HashMap, env, ops::AddAssign};

const INPUT: &str = include_str!("../../inputs/day-01.txt");

/// Parses one `i64` from each line in the given input.
///
/// Empty lines and invalid integers are not supported.
///
/// # Panics
///
/// Panics if a line cannot be parsed as an `i64`.
fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

/// Counts the frequncies of each unique value in the input.
fn frequencies(input: Vec<i64>) -> Vec<(i64, usize)> {
    let mut counts = HashMap::new();

    for value in input {
        counts.entry(value).or_insert(0).add_assign(1);
    }

    counts.into_iter().collect()
}

/// Takes the first N keys and returns their combined product.
fn product_of_first_n_keys(n: usize, entries: &[(i64, usize)]) -> i64 {
    entries.iter().take(n).map(|&(key, _)| key).product()
}

/// Solves the first part of the day-01 puzzle.
fn part1(input: &str) -> i64 {
    let mut entries = frequencies(parse(input));

    // sort_unstable is faster by not preserving initial order for equal values.
    // this is fine for our purposes because we instead enforce ordering for equal
    // values by unique key as a secondary sort. this is necessary because
    // a hashmap has a non-deterministic order.
    entries.sort_unstable_by_key(|&(key, count)| (Reverse(count), key));

    product_of_first_n_keys(3, &entries)
}

/// Solves the second part of the day-01 puzzle.
fn part2(input: &str) -> i64 {
    let mut entries = frequencies(parse(input));

    // same as logic as in part1, just in ascending order rather than descending
    entries.sort_unstable_by_key(|&(key, count)| (count, key));

    product_of_first_n_keys(3, &entries)
}

/// Executes our puzzle cli.
fn main() {
    match env::args().nth(1).as_deref() {
        Some("1") => println!("{}", part1(INPUT)),
        Some("2") => println!("{}", part2(INPUT)),
        None => {
            println!("part 1: {}", part1(INPUT));
            println!("part 2: {}", part2(INPUT));
        }
        Some(invalid_input) => {
            println!("invalid input: {invalid_input:?}. Options are: 1, 2, or empty.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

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

    #[rstest]
    #[case::sample(SAMPLE, 186_276)]
    fn part1_samples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::sample(SAMPLE, 193_050)]
    fn part2_samples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part2(input), expected);
    }
}
