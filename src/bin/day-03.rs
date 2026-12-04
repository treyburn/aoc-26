//! Advent of Code 2026, day-03.
use std::{
    cmp::max,
    collections::{BTreeMap, BTreeSet, btree_map},
    env,
};

const INPUT: &str = include_str!("../../inputs/day-03.txt");

// `Cols` and `Rows` are just aliases for our BTree's for legibility
type Col = BTreeSet<usize>;
type Rows = BTreeMap<usize, Col>;

/// `Map2D` is a sparse map built off an BTree for iteration ordering gurantees
struct Map2D {
    store: Rows,
    size: usize,
}

impl Map2D {
    fn new() -> Self {
        Self {
            store: BTreeMap::new(),
            size: 0,
        }
    }

    /// `with_size` allows for setting the overall size of the map. Used when handling skew.
    fn with_size(&mut self, s: usize) {
        self.size = s;
    }

    /// insert an entry given the row and col position.
    fn insert(&mut self, row: usize, col: usize) {
        self.store.entry(row).or_default().insert(col);
    }

    /// retrieve the column entries associated with a row position.
    fn get_row(&self, row: usize) -> Option<&Col> {
        self.store.get(&row)
    }

    /// containment check for a given row, col pair.
    fn contains(&self, row: usize, col: usize) -> bool {
        self.store.get(&row).is_some_and(|cols| cols.contains(&col))
    }

    /// allows for iteration of the rows in the sparse map.
    fn iter(&self) -> btree_map::Iter<'_, usize, Col> {
        self.store.iter()
    }

    /// reads the input size of the map.
    fn size(&self) -> usize {
        self.size
    }
}

/// Iterates over each ascii character in each line and stores the
/// index locations of any '#' characters in the `Map2D`.
///
/// Empty lines are not supported.
///
/// # Panics
///
/// Panics if:
///   - the input is empty
///   - contains characters other than '.' or '#'
///   - the shape of the input is not square (ie len(vertical) == len(horizontal))
fn parse(input: &str) -> Map2D {
    let lines: Vec<&str> = input.trim().lines().collect();
    let size = lines.len();

    assert!(size > 0, "input must contain at least one row");

    let mut map = Map2D::new();
    map.with_size(size);

    for (row, line) in lines.into_iter().enumerate() {
        let width = line.len();
        assert_eq!(width, size, "row {row} has width {width}; expected {size}");

        for (col, cell) in line.chars().enumerate() {
            match cell {
                '#' => map.insert(row, col),
                '.' => {}
                other => panic!(
                    "unexpected character {:?} at row {row}, column {col}",
                    other
                ),
            }
        }
    }

    map
}

/// Solves the first part of the day-03 puzzle.
fn part1(input: &str) -> usize {
    let map = parse(input);
    let mut count: usize = 0;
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
                if map.contains(top_row + col_diff, *left_col)
                    && map.contains(top_row + col_diff, *right_col)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Solves the second part of the day-03 puzzle.
fn part2(input: &str) -> usize {
    let map = parse(input);
    let mut count: usize = 0;
    // first we iterate over the rows
    for (top_row, cols) in map.iter() {
        // then we iterate over the left position
        for left_col in cols {
            // at this point - we know the top_left position
            // now we need to determine the top_right position
            // which may be skewed, but may also not be skewed.
            // so we need to figure out how much skew we will handle
            // and collect rows from there to get the top_right
            let mut skew = 0usize;
            let max_skew = max(*left_col, map.size() - left_col);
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

                    if map.contains(top_row + col_diff, left_col - skew)
                        && map
                            // we need to add the skew because our bottom right corner is farther down
                            .contains(top_row + col_diff + skew, right_col - skew)
                    {
                        count += 1;
                    }
                }
                skew += 1;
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
    use rstest::rstest;

    const AXIS_ALIGNED: &str = "\
#...#
.....
.....
.....
#...#";

    const UNIT_SQUARE: &str = "\
.....
.....
.##..
.##..
.....";

    const MIXED: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const OUTER_AND_INNER: &str = "\
#..#
.##.
.##.
#..#";

    const OUTER_AND_OFFSET_INNER: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const TWO_ON_7X7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const IRREGULAR: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const FIVE_ALIGNED: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const DENSE_5X5: &str = "\
#####
#####
#####
#####
#####";

    const DENSE_7X7: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    const ROTATED_1: &str = "\
.#...
....#
.....
#....
...#.";

    const ROTATED_2: &str = "\
..#..
.....
#...#
.....
..#..";

    const ROTATED_3: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

    const SIX_WITH_ALIGNED_GRID: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const SIX_ROTATED: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    #[rstest]
    #[case::axis_aligned(AXIS_ALIGNED, 1)]
    #[case::unit_square(UNIT_SQUARE, 1)]
    #[case::mixed(MIXED, 1)]
    #[case::outer_and_inner(OUTER_AND_INNER, 2)]
    #[case::outer_and_offset_inner(OUTER_AND_OFFSET_INNER, 2)]
    #[case::two_on_7x7(TWO_ON_7X7, 2)]
    #[case::irregular(IRREGULAR, 2)]
    #[case::five_aligned(FIVE_ALIGNED, 5)]
    #[case::dense_5x5(DENSE_5X5, 30)]
    #[case::dense_7x7(DENSE_7X7, 91)]
    fn part1_samples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::axis_aligned(AXIS_ALIGNED, 1)]
    #[case::rotated_1(ROTATED_1, 1)]
    #[case::rotated_2(ROTATED_2, 1)]
    #[case::rotated_3(ROTATED_3, 1)]
    #[case::six_with_aligned_grid(SIX_WITH_ALIGNED_GRID, 6)]
    #[case::six_rotated(SIX_ROTATED, 6)]
    #[case::mixed(MIXED, 5)]
    #[case::dense_7x7(DENSE_7X7, 196)]
    fn part2_samples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input), expected);
    }
}
