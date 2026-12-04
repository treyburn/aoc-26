//! Advent of Code 2026, day-03.
use std::{
    cmp::max,
    collections::{BTreeMap, BTreeSet, btree_map},
    env,
};

const INPUT: &str = include_str!("../../inputs/day-03.txt");

type Col = BTreeSet<usize>;
type Rows = BTreeMap<usize, Col>;

#[derive(Clone)]
struct Map2D {
    store: Rows,
    length: usize,
}

impl Map2D {
    fn new() -> Map2D {
        Map2D {
            store: BTreeMap::new(),
            length: 0,
        }
    }

    fn with_length(&mut self, len: usize) {
        self.length = len
    }

    fn insert(&mut self, row: usize, col: usize) {
        self.store.entry(row).or_insert(BTreeSet::new()).insert(col);
    }

    fn get_row(&self, row: usize) -> Option<Col> {
        self.store.get(&row).cloned()
    }

    fn check_occupied(self, row: usize, col: usize) -> bool {
        let row = self.store.get(&row);
        match row {
            Some(row) => row.get(&col).is_some(),
            None => false,
        }
    }

    fn iter(&self) -> btree_map::Iter<'_, usize, Col> {
        self.store.iter()
    }

    fn len(self) -> usize {
        self.length
    }
}

/// Iterates over each character in each line and stores the
/// index locations of any '#' characters in the Map2D.
///
/// Empty lines are not supported.
///
/// # Panics
///
/// Panics if the length of every line is not equal to the
/// length of total lines. IE the input must be a square.
fn parse(input: &str) -> Map2D {
    let mut map = Map2D::new();
    let mut max_x = 0;
    let mut max_y = 0;
    let mut current_y = 0;
    for (row, line) in input.trim().lines().enumerate() {
        max_x += 1;
        // handles first row iteration
        if max_y == 0 {
            max_y = current_y
        }
        // safe even on first iteration
        assert_eq!(max_y, current_y);
        // reset to 0 for next iteration.
        current_y = 0;
        for (col, c) in line.trim().chars().enumerate() {
            current_y += 1;
            if c == '#' {
                map.insert(row, col);
            }
        }
    }
    // asserts that out input was in fact a square
    assert_eq!(max_x, max_y);

    map.with_length(max_x);
    map
}

/// Solves the first part of the day-03 puzzle.
fn part1(input: &str) -> i64 {
    let map = parse(input);
    let mut count: i64 = 0;
    // first we iterate over the rows
    for (top_row, cols) in map.iter() {
        // then we iterate over the left position
        for (idx, left_col) in cols.iter().enumerate() {
            // then we iterate over the right position (if any remain after skipping the already used left columns)
            // note that idx is zero indexed but skip is not
            for right_col in cols.iter().skip(idx + 1) {
                // then we calcualte the diff between right and left as we must use the same diff between top and bottom
                let col_diff = right_col - left_col;
                // we already know top_left and top_right are occuped - so just need to check for bottom_left and bottom_right
                if map.clone().check_occupied(top_row + col_diff, *left_col)
                    && map.clone().check_occupied(top_row + col_diff, *right_col)
                {
                    count += 1
                }
            }
        }
    }
    count
}

/// Solves the second part of the day-03 puzzle.
fn part2(input: &str) -> i64 {
    let map = parse(input);
    let mut count: i64 = 0;
    // first we iterate over the rows
    for (top_row, cols) in map.iter() {
        // then we iterate over the left position
        for left_col in cols.iter() {
            // at this point - we know the top_left position
            // now we need to determine the top_right position
            // which may be skewed, but may also not be skewed.
            // so we need to figure out how much skew we will handle
            // and collect rows from there to get the top_right
            let mut skew = 0usize;
            let max_skew = max(*left_col, map.clone().len() - left_col);
            while skew <= max_skew {
                // we need to apply our skew now to get the skewed row. on iteration 0 this is the same row as top_row.
                let Some(row) = map.get_row(*top_row + skew) else {
                    skew += 1;
                    continue;
                };
                // ok - so now we have our top_right and can use skew from here to check for out bottom
                for right_col in row.iter().filter(|x| *x > left_col) {
                    let col_diff = right_col - left_col;

                    // can't be a col_diff of zero - this is a quirk of needing to handling skew - only happens on first iteration.
                    if col_diff == 0 {
                        continue;
                    }

                    // no point in continuing if we buffer underflow
                    if *left_col < skew || *right_col < skew {
                        break;
                    }

                    if map
                        .clone()
                        .check_occupied(top_row + col_diff, left_col - skew)
                        && map
                            .clone()
                            // we need to add the skew because our bottom right corner is farther down
                            .check_occupied(top_row + col_diff + skew, right_col - skew)
                    {
                        count += 1
                    }
                }
                skew += 1
            }
        }
    }
    count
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
    fn part1_sample() {
        const SAMPLE_0: &str = "\
        #...#
        .....
        .....
        .....
        #...#";

        const SAMPLE_1: &str = "\
        #...#
        .....
        .....
        .....
        #...#";

        const SAMPLE_2: &str = "\
        .....
        .....
        .##..
        .##..
        .....";

        const SAMPLE_3: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        const SAMPLE_4: &str = "\
        #..#
        .##.
        .##.
        #..#";

        const SAMPLE_5: &str = "\
        #...#
        .....
        ..#.#
        .....
        #.#.#";

        const SAMPLE_6: &str = "\
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";

        const SAMPLE_7: &str = "\
        .##..
        .##.#
        .....
        #.##.
        ..##.";

        const SAMPLE_8: &str = "\
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";

        const SAMPLE_9: &str = "\
        #####
        #####
        #####
        #####
        #####";

        const SAMPLE_10: &str = "\
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

        const SAMPLE_11: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        assert_eq!(part1(SAMPLE_0), 1);
        assert_eq!(part1(SAMPLE_1), 1);
        assert_eq!(part1(SAMPLE_2), 1);
        assert_eq!(part1(SAMPLE_3), 1);
        assert_eq!(part1(SAMPLE_4), 2);
        assert_eq!(part1(SAMPLE_5), 2);
        assert_eq!(part1(SAMPLE_6), 2);
        assert_eq!(part1(SAMPLE_7), 2);
        assert_eq!(part1(SAMPLE_8), 5);
        assert_eq!(part1(SAMPLE_9), 30);
        assert_eq!(part1(SAMPLE_10), 91);
        assert_eq!(part1(SAMPLE_11), 1);
    }

    #[test]
    fn part2_sample() {
        const SAMPLE_0: &str = "\
        #...#
        .....
        .....
        .....
        #...#";

        const SAMPLE_1: &str = "\
        .#...
        ....#
        .....
        #....
        ...#.";

        const SAMPLE_2: &str = "\
        ..#..
        .....
        #...#
        .....
        ..#..";

        const SAMPLE_3: &str = "\
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";

        const SAMPLE_4: &str = "\
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";

        const SAMPLE_5: &str = "\
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";

        const SAMPLE_6: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        const SAMPLE_7: &str = "\
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

        assert_eq!(part2(SAMPLE_0), 1);
        assert_eq!(part2(SAMPLE_1), 1);
        assert_eq!(part2(SAMPLE_2), 1);
        assert_eq!(part2(SAMPLE_3), 1);
        assert_eq!(part2(SAMPLE_4), 6);
        assert_eq!(part2(SAMPLE_5), 6);
        assert_eq!(part2(SAMPLE_6), 5);
        assert_eq!(part2(SAMPLE_7), 196);
    }
}
