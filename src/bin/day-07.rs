//! Advent of Code 2026, day-07.
use regex::Regex;
use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    env,
    str::FromStr,
    sync::LazyLock,
};

static AT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^is at (?<x>\d+),(?<y>\d+)$").unwrap());

static FROM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<to>\S+)$").unwrap());

static BETWEEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^is between (?<start>\S+) and (?<end>\S+)$").unwrap());

static X_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<to>\S+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<x>\S)$").unwrap()
});

const INPUT: &str = include_str!("../../inputs/day-07.txt");

const SHOVEL: &str = "SHOVEL";
const X: &str = "X";

type Coordinate = (usize, usize);

type Relative = (i64, i64);

type Identifier = String;

#[derive(Debug, PartialEq, Clone)]
enum Position {
    At { coords: Coordinate },
    From { delta: Relative, to: Identifier },
    Between { start: Identifier, end: Identifier },
}

#[derive(Debug, PartialEq, Clone)]
struct Location {
    label: Identifier,
    pos: Position,
    coords: Cell<Option<Coordinate>>,
}

impl FromStr for Location {
    type Err = String;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        // this puzzle has a bullshit part 2 where we need to invert parsing for X
        if input.contains("from X") {
            let caps = X_RE
                .captures(input)
                .ok_or_else(|| format!("invalid handling of X case"))?;
            let mut delta: Relative = (
                caps["dx"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
                caps["dy"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
            );

            // we need to invert these because this was written up going TO X instead of FROM X
            delta.0 *= -1;
            delta.1 *= -1;

            return Ok(Location {
                label: caps["x"].to_string(),
                pos: Position::From {
                    delta,
                    to: caps["to"].to_string(),
                },
                coords: Cell::new(None),
            });
        }

        // otherwise proceed like normal
        let Some((label, remainder)) = input.split_once(" ") else {
            return Err(format!("invalid input: {input}"));
        };

        if remainder.contains("is at") {
            // 2. start with shovel
            // 2. start with SHOVEL and look at it's coords
            //    if Some(coords) - return
            let caps = AT_RE
                .captures(remainder)
                .ok_or_else(|| format!("invalid input: {input}"))?;
            let coords: Coordinate = (
                caps["x"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
                caps["y"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
            );
            return Ok(Location {
                label: label.to_string(),
                pos: Position::At { coords },
                coords: Cell::new(Some(coords)),
            });
        }

        if remainder.contains(" from ") {
            let caps = FROM_RE
                .captures(remainder)
                .ok_or_else(|| format!("invalid input: {input}"))?;
            let delta: Relative = (
                caps["dx"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
                caps["dy"]
                    .parse()
                    .map_err(|err| format!("invalid input: {input}: {err}"))?,
            );
            return Ok(Location {
                label: label.to_string(),
                pos: Position::From {
                    delta,
                    to: caps["to"].to_string(),
                },
                coords: Cell::new(None),
            });
        }

        if remainder.contains("is between") {
            let caps = BETWEEN_RE
                .captures(remainder)
                .ok_or_else(|| format!("invalid input: {input}"))?;
            return Ok(Location {
                label: label.to_string(),
                pos: Position::Between {
                    start: caps["start"].to_string(),
                    end: caps["end"].to_string(),
                },
                coords: Cell::new(None),
            });
        }

        Err(format!("invalid input: {input}"))
    }
}

fn parse(input: &str) -> Vec<Location> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect()
}

fn dfs_resolve_coordinates(key: &str, lookup: &mut HashMap<String, Location>) -> Coordinate {
    // start our queue with an initial value of SHOVEL as we will do a DFS to resolve the coords from here
    let mut queue = VecDeque::from([key]);

    // loop our queue as long as there are locations to resolve
    while let Some(current) = queue.pop_front() {
        let loc = &lookup[current];
        if loc.coords.get().is_some() {
            continue;
        }

        match &loc.pos {
            // with FROM we only need to resolve the TO's coordinates and apply the delta
            Position::From { delta, to } => {
                // TO has known coordinates then we can derive our coordinates by applying the delta
                if let Some(to_coords) = lookup[to].coords.get() {
                    loc.coords.set(Some((
                        (to_coords.0 as i64 + delta.0) as usize,
                        (to_coords.1 as i64 + delta.1) as usize,
                    )))
                    // otherwise we need to resolve TO before we can resolve the current loc
                } else {
                    // 1. push current back in front of queue
                    // 2. then push TO in front of it
                    queue.push_front(current);
                    queue.push_front(to);
                }
            }
            Position::Between { start, end } => {
                let s = lookup[start].coords.get();
                let e = lookup[end].coords.get();
                match (s, e) {
                    // if both coord resolve, then we can update loc's coords with the midpoint
                    (Some(s), Some(e)) => loc.coords.set(Some(((s.0 + e.0) / 2, (s.1 + e.1) / 2))),
                    // if just start is none, then we need to resolve start before we can resolve the current loc
                    (None, Some(_)) => {
                        queue.push_front(current);
                        queue.push_front(start);
                    }
                    // if just end is none, then we need to resolve end before we can resolve the current loc
                    (Some(_), None) => {
                        queue.push_front(current);
                        queue.push_front(end);
                    }
                    // if both are none, then both start and end must be resolved before we can resolve current loc
                    (None, None) => {
                        queue.push_front(current);
                        queue.push_front(end);
                        queue.push_front(start);
                    }
                }
            }
            Position::At { .. } => unreachable!(),
        }
    }

    lookup[key].coords.get().unwrap_or((0, 0))
}

fn part1(input: &str) -> Coordinate {
    // the idea here is as follows:
    // 1. stick every Location in a map
    // -- continue into `dfs_resolve_coordinates` --
    // 2. start with shovel - stick in a queue
    // 3. perform a DFS using the queue. traverse the graph of Nodes via `Position`
    // 4. if the position can be resolved (because the linked Node it depends on has known coords), then update coords
    // 5. otherwise - add self back to the front of the queue, then add the dependency nodes (either 1 for FROM or up to 2 for BETWEEN)
    // 6. while loop the queue until the leafs have resolved their coords then we let the queue popping handle the backtrack.
    let mut lookup = HashMap::new();
    let locations = parse(input);

    // for every location in our initial list
    for loc in locations {
        // create a lookup entry
        lookup.insert(loc.label.clone(), loc);
    }

    dfs_resolve_coordinates(SHOVEL, &mut lookup)
}

/// Solves the second part of the day-07 puzzle.
fn part2(input: &str) -> Coordinate {
    let mut lookup = HashMap::new();
    let locations = parse(input);

    // for every location in our initial list
    for loc in locations {
        let dupe_print = loc.clone();
        // create a lookup entry
        let got = lookup.insert(loc.label.clone(), loc);
        if got.is_some() {
            // this realization is where i cried and gave up on AOC.
            // the whole thing is a graph of functions - and you need to write some kind of constraint solver.
            println!("Duplicate insertion: from {got:?} to {dupe_print:?}")
        }
    }

    dfs_resolve_coordinates(X, &mut lookup)
}

/// Executes our puzzle cli.
fn main() {
    match env::args().nth(1).as_deref() {
        Some("1") => println!("{:?}", part1(INPUT)),
        Some("2") => println!("{:?}", part2(INPUT)),
        None => {
            println!("part 1: {:?}", part1(INPUT));
            println!("part 2: {:?}", part2(INPUT));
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
    A is at 10606,13707
    B is +17,-161 from A
    C is -91,+60 from D
    E is at 10379,13888
    G is +0,-0 from H
    SHOVEL is between F and C
    F is at 9960,13817
    D is between E and B
    ";

    #[rstest]
    #[case::at("A is at 10606,13707", Ok(Location{
        label: "A".to_string(),
        pos: Position::At { coords: (10606,13707)},
        coords: Some((10606,13707)).into(),
    }))]
    #[case::from_pos_neg("B is +17,-161 from A", Ok(Location{
        label: "B".to_string(),
        pos: Position::From { delta: (17,-161), to: "A".to_string() },
        coords: None.into(),
    }))]
    #[case::from_neg_pos("C is -91,+60 from D", Ok(Location {
        label: "C".to_string(),
        pos: Position::From { delta: (-91,60), to: "D".to_string() },
        coords: None.into(),
    }))]
    #[case::from_zeros("G is +0,-0 from H", Ok(Location {
        label: "G".to_string(),
        pos: Position::From { delta: (0,0), to: "H".to_string() },
        coords: None.into(),
    }))]
    #[case::between("SHOVEL is between F and C", Ok(Location {
        label: "SHOVEL".to_string(),
        pos: Position::Between { start: "F".to_string(), end: "C".to_string() },
        coords: None.into(),
    }))]
    #[case::x("RKBB is +265,-93 from X", Ok(Location {
        label: "X".to_string(),
        pos: Position::From { delta: (-265,93), to: "RKBB".to_string() },
        coords: None.into()
    }))]
    fn location_from_str(#[case] input: &str, #[case] expected: Result<Location, String>) {
        assert_eq!(Location::from_str(input), expected);
    }

    #[rstest]
    #[case::sample(SAMPLE, (10185,13797))]
    fn part1_samples(#[case] input: &str, #[case] expected: Coordinate) {
        assert_eq!(part1(input), expected);
    }

    // not test cases given for part 2 - fucking rude.
    // #[rstest]
    // #[case::sample(SAMPLE, (10185,13797))]
    // fn part2_samples(#[case] input: &str, #[case] expected: Coordinate) {
    //     assert_eq!(part2(input), expected);
    // }
}
