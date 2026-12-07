//! Advent of Code 2026, day-04.
use std::env;

const INPUT: &str = include_str!("../../inputs/day-04.txt");

/// Parses the inpuit into a nested vec of chars for each line
fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect())
        .collect()
}

/// Solves the first part of the day-04 puzzle.
fn part1(input: &str) -> usize {
    let lines = parse(input);
    let mut total = 0usize;

    for line in lines {
        total += minimal_repeating_barcode(&line).len();
    }

    total
}

/// Solves the second part of the day-04 puzzle.
fn part2(input: &str) -> usize {
    let lines = parse(input);
    let combined: Vec<char> = lines.iter().flatten().copied().collect();
    minimal_repeating_barcode(&combined).len()
}

/// finds the minimal repeating sequence where no characters collide
fn minimal_repeating_barcode(input: &[char]) -> Vec<char> {
    // an empty input is invalid
    assert_ne!(input, []);

    // iterate over repeating periodic interval length - between 1 and the entire input
    'repeating_period: for period in 1..=input.len() {
        let mut slots: Vec<Option<char>> = vec![None; period];

        for (idx, &c) in input.iter().enumerate() {
            // leave any '?' slots as None to be claimed by a known char
            if c == '?' {
                continue;
            }

            // take the modulus of the enumerate idx to get our wrapping
            // cursor position in the
            let slot = &mut slots[idx % period];

            match slot {
                // an unclaimed slot (?) get's claimed on first visit by a known char
                None => *slot = Some(c),
                // continue if the slot values are the same
                Some(existing) if *existing == c => {}
                // remaining cases mean we have a collision of chars
                // therefore we can rule out this repeating periodic interval and move on the next
                Some(_) => continue 'repeating_period,
            }
        }

        // replace any unclaimed `?` chars with `r` as a default for idempotency of tests
        return slots.iter().map(|slot| slot.unwrap_or('r')).collect();
    }

    unreachable!("we cannot reach this as the final period is the full full input")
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

    const SCRAMBLED_2: &str = "\
    rro??
    ?g
    ?g???
    ??r?????
    ??g?
    ??
    yy?v?o
    ???v
    b?g??
    ?y??v?or
    ????r?o
    ??
    ?????
    ?r??v?r
    ";

    #[rstest]
    #[case::scrambled(SCRAMBLED, 16)]
    fn part1_samples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::rgb(&['r','g','b','r','g','b','r','g','b','r'], vec!['r','g','b'])]
    #[case::rvr(&['?','r','v'], vec!['v', 'r'])]
    #[case::ovy(&['o','?','?','v','?','?','?','y'], vec!['o','r','y','v','r'])] // the example from AoC was misleading
    #[case::bvbg(&['?','?','b','g','?','v','?','?'], vec!['r','v','b','g'])] // the example from AoC was misleading
    #[case::all_b(&['?','?','b','?','?','?','?','?'], vec!['b'])]
    #[case::full_rand(&['?','?','?'], vec!['r'])]
    #[case::additional_grow_after_replace(&['?','r','g','?'], vec!['g','r'])]
    #[case::additional_recheck_earlier_after_replace(&['r','g','?','?'], vec!['r','g'])]
    #[case::additional_unknown_doesnt_eliminate_later_conflict(&['r','?','g',], vec!['r','r','g'])]
    #[case::additional_unknown_determines_entire_cycle(&['r','?'], vec!['r'])]
    fn test_minimal_barcode(#[case] input: &[char], #[case] expected: Vec<char>) {
        assert_eq!(minimal_repeating_barcode(input), expected);
    }

    #[rstest]
    #[case::scrabled(SCRAMBLED_2, 16)]
    fn part2_samples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input), expected);
    }
}
