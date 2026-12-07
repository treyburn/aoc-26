//! Advent of Code 2026, day-04.
use std::env;

const INPUT: &str = include_str!("../../inputs/day-04.txt");

/// Parses one `i64` from each line in the given input.
///
/// Empty lines and invalid integers are not supported.
///
/// # Panics
///
/// Panics if a line cannot be parsed as an `i64`.
fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect())
        .collect()
}

/// Solves the first part of the day-04 puzzle.
fn part1(input: &str) -> i64 {
    let _ = parse(input);
    todo!()
}

/// Solves the second part of the day-04 puzzle.
fn part2(input: &str) -> i64 {
    let _ = parse(input);
    todo!()
}

fn parse_minimal_barcode(input: &Vec<char>) -> Vec<char> {
    // seems like we need some kind of sliding window algo with a pointer
    //      pointer A keeps track of where we are in the sliding window
    //      pointer A will wrap back to the begininng when it hits the end of the sliding window
    // basically - ptr begins position 0, array begins empty
    // if empty - append
    // if value from input == sliding_window[ptr]
    //      increment ptr position
    // else append the diff between enumerated idx and len of current window (because we must include everything behind it)
    // i think we also need to cast UNKNOWNS into KNOWS when we travel over them

    let mut ptr = 0usize;
    let mut window: Vec<char> = Vec::with_capacity(input.len());
    for (idx, &c) in input.iter().enumerate() {
        // handle wrapping if ptr overflowed
        if ptr >= window.len() {
            ptr = 0;
        }

        // handle the initial case
        if window.is_empty() {
            window.push(c);
            continue;
        }

        match window.get(ptr) {
            Some('?') => {
                window[ptr] = c;
            }
            Some(v) if *v == c => {
                ptr += 1;
            }
            Some(_) if c == '?' => {
                ptr += 1;
            }
            None => panic!("ptr overflowed"),
            _ => {
                let start = window.len();
                window.extend_from_slice(&input[start..=idx]);
            }
        }
    }

    window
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

    const SCRAMBLED: &str = "\
    rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???
    ";

    #[rstest]
    #[case::scrambled(SCRAMBLED, 16)]
    fn part1_samples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::rgb(&vec!['r','g','b','r','g','b','r','g','b','r'], vec!['r','g','b'])]
    #[case::rvr(&vec!['?','r','v'], vec!['v', 'r'])]
    #[case::ovy(&vec!['o','?','?','v','?','?','?','y'], vec!['o','v','y','v','o'])]
    #[case::bvbg(&vec!['?','?','b','g','?','v','?','?'], vec!['b','v','b','g'])]
    #[case::all_b(&vec!['?','?','b','?','?','?','?','?'], vec!['b'])]
    #[case::full_rand(&vec!['?','?','?'], vec!['r'])]
    fn test_minimal_barcode(#[case] input: &Vec<char>, #[case] expected: Vec<char>) {
        assert_eq!(parse_minimal_barcode(input), expected);
    }

    #[rstest]
    #[case::scrabled(SCRAMBLED, 0)]
    fn part2_samples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part2(input), expected);
    }
}
