//! Advent of Code 2026, day-05.
use std::{
    collections::{HashSet, VecDeque},
    env,
    str::FromStr,
};

const INPUT: &str = include_str!("../../inputs/day-05.txt");

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord, Clone, Copy, Hash)]
enum Action {
    Append(i32),
    Mult(i32),
    Div(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl Action {
    /// `apply` takes an input and applies the action to it.
    /// The result returned is the input if the new result would exceed 4 digits in length.
    fn apply(&self, input: i32) -> Result<i32, String> {
        let new_value = match self {
            Action::Append(val) => input * 10 + val,
            Action::Mult(val) => input * val,
            Action::Div(val) => input
                .checked_div(*val)
                .ok_or_else(|| format!("division err: {input}/{val}"))?,
            Action::Replace(from, to) => format!("{input}")
                .replace(&format!("{from}"), &format!("{to}"))
                .parse()
                .map_err(|err| format!("invlaide replacement: {input}|{from}->{to}: {err}"))?,
            Action::Octal => format!("{input:o}")
                .parse()
                .map_err(|err| format!("invalid octal parse: {input}->{input:o}: {err}"))?,
            Action::Backspace => input / 10,
        };

        if new_value >= 10_000 {
            Ok(input)
        } else {
            Ok(new_value)
        }
    }
}

impl FromStr for Action {
    type Err = String;

    // converts a valid &str into an Action value. Expects values to be expressed within brackets.
    // Errors otherwise.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        // helper for parsing a str into an i32
        fn number(raw: &str) -> Result<i32, String> {
            raw.parse::<i32>()
                .map_err(|error| format!("invalid number `{raw}`: {error}"))
        }

        // strip [abc] into abc
        let body = input
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("expected an action enclosed in `[]`: `{input}`"))?;

        match body {
            "oct" => Ok(Action::Octal),
            "bksp" => Ok(Action::Backspace),
            _ => {
                if let Some((from, to)) = body.split_once("->") {
                    Ok(Action::Replace(number(from)?, number(to)?))
                } else if let Some(raw) = body.strip_prefix('*') {
                    Ok(Action::Mult(number(raw)?))
                } else if let Some(raw) = body.strip_prefix('/') {
                    Ok(Action::Div(number(raw)?))
                } else {
                    Ok(Action::Append(number(body)?))
                }
            }
        }
    }
}

/// Parses each [action] entry into an action and returns a vec of actions.
///
/// # Panics
///
/// Panics if a segment of string cannot be parsed as a `Action`.
fn parse(input: &str) -> Vec<Action> {
    input
        .trim()
        .split_whitespace()
        .map(|action| Action::from_str(action).expect("invalid action"))
        .collect()
}

/// Solves the first part of the day-05 puzzle.
///
/// # Panics
///
/// Panics if an action cannot be applied without error.
fn part1(input: &str) -> i32 {
    // i think we just need to iterate over every possible 3 button combo
    // including not pressing any button - ie [None, None, None] is a valid 3 button combo
    let actions = parse(input);
    let actions_len = actions.len();
    let mut unique_nums: HashSet<i32> = HashSet::new();

    for first_action_idx in 0..=actions_len {
        for second_action_idx in 0..actions_len {
            for third_action_idx in 0..actions_len {
                let mut result = 0;
                if let Some(first) = actions.get(first_action_idx) {
                    result = first.apply(result).expect("failed to apply action");
                }
                if let Some(second) = actions.get(second_action_idx) {
                    result = second.apply(result).expect("failed to apply action");
                }
                if let Some(third) = actions.get(third_action_idx) {
                    result = third.apply(result).expect("failed to apply action");
                }

                unique_nums.insert(result);
            }
        }
    }

    unique_nums.into_iter().sum()
}

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Copy, Hash)]
struct Entry {
    previous: i32,
    action: Action,
}

/// Solves the second part of the day-05 puzzle.
///
/// # Panics
///
/// Panics if an action cannot be applied without error.
fn part2(input: &str) -> i32 {
    // i think what we want is some kind of dfs style queue with backtracking
    // we will need to keep track of the result at that part of the queue
    // any time we get a result equal to the first - then that branch is dead and we backtrack
    // every result (unless the same as before) gets pushed to the Set
    let actions = parse(input);
    let mut unique_nums: HashSet<i32> = HashSet::new();
    let mut queue: VecDeque<Entry> = VecDeque::new();
    let mut have_visited: HashSet<Entry> = HashSet::new();

    // seed the initial queue
    for action in actions.iter().copied() {
        queue.push_back(Entry {
            previous: 0,
            action,
        });
    }

    while let Some(ent) = queue.pop_front() {
        if !have_visited.insert(ent) {
            continue;
        }
        let result = ent.action.apply(ent.previous).expect("failed to apply");
        unique_nums.insert(result);

        if result != ent.previous {
            for action in actions.iter().copied() {
                queue.push_front(Entry {
                    previous: result,
                    action,
                });
            }
        }
    }

    unique_nums.into_iter().sum()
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

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[rstest]
    #[case::sample(SAMPLE, 4_268)]
    fn part1_samples(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::sample(SAMPLE, 35_332_647)]
    fn part2_samples(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part2(input), expected);
    }

    #[rstest]
    #[case::append("[3]", Ok(Action::Append(3)))]
    #[case::mult("[*11]", Ok(Action::Mult(11)))]
    #[case::div("[/7]", Ok(Action::Div(7)))]
    #[case::replace("[1->8]", Ok(Action::Replace(1, 8)))]
    #[case::octal("[oct]", Ok(Action::Octal))]
    #[case::backspace("[bksp]", Ok(Action::Backspace))]
    fn action_from_str(#[case] input: &str, #[case] expected: Result<Action, String>) {
        assert_eq!(Action::from_str(input), expected);
    }

    #[rstest]
    #[case::append_zero(Action::Append(3), 0, Ok(3))]
    #[case::append_three(Action::Append(3), 3, Ok(33))]
    #[case::mult_zero(Action::Mult(11), 0, Ok(0))]
    #[case::mult_123(Action::Mult(11), 123, Ok(1353))]
    #[case::div_118(Action::Div(7), 118, Ok(16))]
    #[case::div_16(Action::Div(7), 16, Ok(2))]
    #[case::replace_101(Action::Replace(1, 8), 101, Ok(808))]
    #[case::replace_0(Action::Replace(0, 8), 0, Ok(8))]
    #[case::octal_123(Action::Octal, 123, Ok(173))]
    #[case::octal_173(Action::Octal, 173, Ok(255))]
    #[case::backspace_26(Action::Backspace, 26, Ok(2))]
    #[case::backspace_2(Action::Backspace, 2, Ok(0))]
    fn apply_values(
        #[case] input: Action,
        #[case] from: i32,
        #[case] expected: Result<i32, String>,
    ) {
        assert_eq!(input.apply(from), expected);
    }
}
