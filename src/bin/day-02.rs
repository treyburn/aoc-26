//! Advent of Code 2026, day-02.
use std::{collections::HashMap, env, iter::repeat_n, ops::AddAssign};

const INPUT: &str = include_str!("../../inputs/day-02.txt");

/// Color represents the waypoints in our puzzle with their relative index location.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

/// `TryFrom` allows for converting a char into a Color value, if possible.
impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            invalid => Err(format!("invalid value: {invalid}")),
        }
    }
}

impl Color {
    /// returns the literal value of the color - representing its index location.
    fn value(self) -> i32 {
        self as i32
    }

    /// returns the distance value from the current to the next location, wrapping around if necessary.
    fn distance_to_next(self, next: Color) -> i32 {
        let result = next.value() - self.value();
        if result <= 0 { result + 6 } else { result }
    }

    /// returns the color farthest away via wrapping.
    fn farthest_neighbor(self) -> Color {
        match self {
            Color::Red => Color::Violet,
            Color::Orange => Color::Red,
            Color::Yellow => Color::Orange,
            Color::Green => Color::Yellow,
            Color::Blue => Color::Green,
            Color::Violet => Color::Blue,
        }
    }
}

/// Counts the frequncies of each unique value in the input.
fn frequencies(input: Vec<Color>) -> HashMap<Color, usize> {
    let mut counts: HashMap<Color, usize> = HashMap::new();

    for value in input {
        counts.entry(value).or_insert(0).add_assign(1);
    }

    counts
}

/// Parses one `Color` from each character in the given input.
///
/// Empty lines and unexpected characters are not supported.
///
/// # Panics
///
/// Panics if a character cannot be parsed as a `Color`.
fn parse(input: &str) -> Vec<Color> {
    input
        .trim()
        .chars()
        .map(|c| Color::try_from(c).unwrap())
        .collect()
}

/// follows the given input order and returns the distance when traversing roygbv coordinates.
fn measure_distance(input: Vec<Color>) -> i32 {
    let distance = input
        .into_iter()
        .fold((Color::Red, 0), |(prev, mut acc), c| {
            acc += prev.distance_to_next(c);
            (c, acc)
        });
    distance.1
}

/// sorts the input color coordinates into a distance maximizing order.
fn sort_for_max_distance(input: Vec<Color>) -> Vec<Color> {
    // destructure the input into a frequency map
    let mut counts = frequencies(input);
    let mut current: Color = Color::Red;
    let mut steps: Vec<Color> = Vec::with_capacity(counts.len());
    // then re-build the order using current (wrapping) then on to farthest neighbor (if present)
    while !counts.is_empty() {
        let count = counts.remove(&current).unwrap_or(0usize);
        steps.extend(repeat_n(current, count));
        current = current.farthest_neighbor();
    }
    steps
}

/// Solves the first part of the day-02 puzzle.
fn part1(input: &str) -> i32 {
    let steps = parse(input);
    measure_distance(steps)
}

/// Solves the second part of the day-02 puzzle.
fn part2(input: &str) -> i32 {
    let steps = parse(input);
    let steps = sort_for_max_distance(steps);
    measure_distance(steps)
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

    #[test]
    fn part1_samples() {
        const SAMPLE_0: &str = "obbvb";
        const SAMPLE_1: &str = "roygbv";
        const SAMPLE_2: &str = "vbgyor";
        const SAMPLE_3: &str = "vvvvvv";

        assert_eq!(part1(SAMPLE_0), 16);
        assert_eq!(part1(SAMPLE_1), 11);
        assert_eq!(part1(SAMPLE_2), 30);
        assert_eq!(part1(SAMPLE_3), 35);
    }

    #[test]
    fn part2_sample() {
        const SAMPLE_0: &str = "rybryb";
        const SAMPLE_1: &str = "vrvbvg";
        const SAMPLE_2: &str = "groovyyoyo";
        const SAMPLE_3: &str = "roygbvroygbvroygbv";

        assert_eq!(part2(SAMPLE_0), 32);
        assert_eq!(part2(SAMPLE_1), 33);
        assert_eq!(part2(SAMPLE_2), 55);
        assert_eq!(part2(SAMPLE_3), 103);
    }

    #[test]
    fn part2_sort() {
        const SAMPLE_0: &str = "rybryb";
        const SAMPLE_1: &str = "vrvbvg";
        const SAMPLE_2: &str = "groovyyoyo";
        const SAMPLE_3: &str = "roygbvroygbvroygbv";

        assert_eq!(sort_for_max_distance(parse(SAMPLE_0)), parse("rrbbyy"));
        assert_eq!(sort_for_max_distance(parse(SAMPLE_1)), parse("rvvvbg"));
        assert_eq!(sort_for_max_distance(parse(SAMPLE_2)), parse("rvgyyyoooo"));
        assert_eq!(
            sort_for_max_distance(parse(SAMPLE_3)),
            parse("rrrvvvbbbgggyyyooo")
        );
    }
}
