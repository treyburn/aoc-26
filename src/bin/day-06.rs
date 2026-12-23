//! Advent of Code 2026, day-06.
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry::Vacant},
    env,
};

const INPUT: &str = include_str!("../../inputs/day-06.txt");

const ANCHORS: Anchors = Anchors {
    target_1: (47, 30),
    target_2: (29, 59),
    target_3: (56, 35),
};

const TARGET_NODE: usize = 2026;

type Point = (i64, i64);
type Transform = fn(Point) -> Point;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anchors {
    target_1: Point,
    target_2: Point,
    target_3: Point,
}

fn parse(input: &str) -> Vec<(usize, Vec<usize>)> {
    fn parse_id(s: &str) -> usize {
        s.trim()
            .parse()
            .unwrap_or_else(|e| panic!("invalid number {s:?}: {e}"))
    }

    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (node, edges) = line
                .split_once('-')
                .unwrap_or_else(|| panic!("expected 'node-edge,...' in line {line:?}"));
            (parse_id(node), edges.split(',').map(parse_id).collect())
        })
        .collect()
}

struct Node {
    // unique numeric ID of the Node
    #[expect(dead_code)]
    label: usize,

    // Set of node labels that this node has out outbound edge to
    out_edges: BTreeSet<usize>, // idea: is there a way to express that there can only be 4 potential entries?

    // Set of `Node` labels that this node has an inbound edge from
    in_edges: BTreeSet<usize>, // idea: is there a way to express that there can only be 4 potential entries?

                               // idea: is there a way to express that the sum of out and in edges can only sum to 4?
                               // i suppose you accomplish this through a function signature that does validation and returns a result
}

impl Node {
    fn new(label: usize) -> Self {
        Node {
            label,
            out_edges: BTreeSet::new(),
            in_edges: BTreeSet::new(),
        }
    }

    fn add_inbound(&mut self, from: usize) {
        self.in_edges.insert(from);
    }

    fn remove_inbound(&mut self, from: usize) {
        self.in_edges.remove(&from);
    }

    fn add_outbound(&mut self, to: usize) {
        self.out_edges.insert(to);
    }

    fn remove_outbound(&mut self, to: usize) {
        self.out_edges.remove(&to);
    }

    fn len(&self) -> usize {
        self.in_edges.len() + self.out_edges.len()
    }

    fn neighbors(&self) -> Vec<usize> {
        self.out_edges.union(&self.in_edges).copied().collect()
    }
}

/// `Graph` stores as gaph based on a unique `Node` key in a Btree, as well
/// as keeping count of unique `Counts` and their associate `Node` ids
struct Graph {
    // key: count value, value: set of Node labels belonging to the count
    counts: BTreeMap<usize, BTreeSet<usize>>,

    // key: node label, value: the Node itself
    nodes: BTreeMap<usize, Node>,
}

impl Graph {
    fn new() -> Self {
        Graph {
            counts: BTreeMap::new(),
            nodes: BTreeMap::new(),
        }
    }

    /// inserts a new node into the graph with an initial count entry of 0
    /// this call is idempotent and safe
    fn add_node(&mut self, label: usize) {
        if let Vacant(e) = self.nodes.entry(label) {
            e.insert(Node::new(label));
            self.counts.entry(0).or_default().insert(label);
        }
    }

    /// `add_edge` stores the key-based edge values in the underlying `Node` and
    /// handles all the bookkeeping for edge counts and `Node` edge key storing
    fn add_edge(&mut self, from: usize, to: usize) {
        // get from node
        let from_n = self
            .nodes
            .get_mut(&from)
            .unwrap_or_else(|| panic!("node {from} not found"));
        // store the original length
        let from_n_original_count = from_n.len();
        // add the new outbound
        from_n.add_outbound(to);

        // get to node
        let to_n = self
            .nodes
            .get_mut(&to)
            .unwrap_or_else(|| panic!("node {to} not found"));
        // store the original length
        let to_n_original_count = to_n.len();
        // add the new inbound
        to_n.add_inbound(from);

        // update the edge count bookkeeping for from
        self.move_count(from, from_n_original_count, from_n_original_count + 1);

        // update the edge count bookkeeping for to
        self.move_count(to, to_n_original_count, to_n_original_count + 1);
    }

    /// `drop_node` removes a given `Node` (N) from the `Graph`, cleans up the connected
    /// nodes (E) connected to N (inbound and outbound), and updates the count bookkeeping
    /// for the E values, as well as removing the count entry for N.
    fn drop_node(&mut self, node: usize) {
        let n = self
            .nodes
            .remove(&node)
            .unwrap_or_else(|| panic!("node {node} not found"));

        // Remove the node itself from its own degree bucket.
        self.move_count(node, n.len(), 0);

        // Neighbors with an inbound edge to `node` lose an outbound edge.
        for &e in &n.in_edges {
            let (old_len, new_len) = {
                let neighbor = self
                    .nodes
                    .get_mut(&e)
                    .unwrap_or_else(|| panic!("node {e} not found"));
                let old_len = neighbor.len();
                neighbor.remove_outbound(node);
                (old_len, neighbor.len())
            };
            self.move_count(e, old_len, new_len);
        }

        // Neighbors that `node` had an outbound edge to lose an inbound edge.
        for &e in &n.out_edges {
            let (old_len, new_len) = {
                let neighbor = self
                    .nodes
                    .get_mut(&e)
                    .unwrap_or_else(|| panic!("node {e} not found"));
                let old_len = neighbor.len();
                neighbor.remove_inbound(node);
                (old_len, neighbor.len())
            };
            self.move_count(e, old_len, new_len);
        }
    }

    fn pop_leaf_nodes(&mut self) -> BTreeSet<usize> {
        self.counts.pop_first().expect("graph is empty").1
    }

    fn peek_leaf_nodes(&self) -> BTreeSet<usize> {
        self.counts.get(&2usize).expect("no corners").clone()
    }

    fn peek_root_nodes(&self) -> &BTreeSet<usize> {
        self.counts.last_key_value().expect("graph is empty").1
    }

    fn move_count(&mut self, label: usize, old_len: usize, new_len: usize) {
        if let Some(bucket) = self.counts.get_mut(&old_len) {
            bucket.remove(&label);
            if bucket.is_empty() {
                self.counts.remove(&old_len);
            }
        }
        // don't add a new entry for 0, only counts > 1 allowed.
        if new_len > 0 {
            self.counts.entry(new_len).or_default().insert(label);
        }
    }

    fn distances(&self, from: usize) -> BTreeMap<usize, usize> {
        // create our distance map and init with a 0 distance to self
        let mut distances = BTreeMap::new();
        distances.insert(from, 0);

        let mut queue = VecDeque::new();

        // retrieve our starting neighbors
        let n = self
            .nodes
            .get(&from)
            .unwrap_or_else(|| panic!("node {from} not found"));

        // seed our queue with the initial neighbors
        let neighbors = n.neighbors();
        for neighbor in neighbors {
            queue.push_back((neighbor, 1));
        }

        while let Some((node, distance)) = queue.pop_front() {
            // only process if the node has not yet been visited
            if let Vacant(e) = distances.entry(node) {
                e.insert_entry(distance);

                // read the node
                let n = self
                    .nodes
                    .get(&node)
                    .unwrap_or_else(|| panic!("node {node} not found"));

                // get its neighbors
                let neighbors = n.neighbors();

                // and queue up with an increased distance
                for neighbor in neighbors {
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }

        distances
    }

    fn relative_coordinates(&self) -> BTreeMap<usize, Point> {
        let corners = self.peek_leaf_nodes();
        assert_eq!(corners.len(), 4);

        let corner_a = corners.first().unwrap().to_owned();
        let da = self.distances(corner_a);
        let max_dist = da.values().max().unwrap();
        let side_length = max_dist / 2;

        let next_corners: Vec<usize> = da
            .into_iter()
            .filter_map(|x| {
                if corners.contains(&x.0) {
                    if x.1 == side_length { Some(x.0) } else { None }
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(next_corners.len(), 2);
        let corner_b = next_corners.first().unwrap().to_owned();
        let corner_c = next_corners.last().unwrap().to_owned();

        self.coordinates_from_reference(corner_a, corner_b, corner_c, side_length)
    }

    fn coordinates_from_reference(
        &self,
        a: usize,
        b: usize,
        c: usize,
        side_len: usize,
    ) -> BTreeMap<usize, Point> {
        // x = (da[node] + n - 1 - db[node]) / 2
        // y = (da[node] + n - 1 - dc[node]) / 2
        let da = self.distances(a);
        let db = self.distances(b);
        let dc = self.distances(c);
        let n = side_len as i64;

        let mut result = BTreeMap::new();

        // loop every every node in the graph and to get its coord
        for node in self.nodes.keys() {
            let dist_a = da.get(node).expect("missing node {node} from a").to_owned() as i64;
            let dist_b = db.get(node).expect("missing node {node} from b").to_owned() as i64;
            let dist_c = dc.get(node).expect("missing node {node} from c").to_owned() as i64;
            let x: i64 = (dist_a + n - dist_b) / 2;
            let y: i64 = (dist_a + n - dist_c) / 2;
            result.insert(*node, (x, y));
        }

        result
    }
}

fn find_transform(original: &BTreeMap<usize, Point>, anchors: Anchors) -> Transform {
    let candidates: [Transform; 8] = [
        // Rotations
        |(x, y)| (x, y),   // 0°
        |(x, y)| (-y, x),  // 90°
        |(x, y)| (-x, -y), // 180°
        |(x, y)| (y, -x),  // 270°
        // Reflections
        |(x, y)| (-x, y),  // reflect across X
        |(x, y)| (x, -y),  // reflect across Y
        |(x, y)| (y, x),   // relfect across quadrent
        |(x, y)| (-y, -x), // reflect to opposite quadrent
    ];

    for transformation in candidates {
        if (transformation(find_movement(
            original.get(&2).unwrap().to_owned(),
            original.get(&1).unwrap().to_owned(),
        )) == find_movement(anchors.target_2, anchors.target_1))
            && (transformation(find_movement(
                original.get(&3).unwrap().to_owned(),
                original.get(&1).unwrap().to_owned(),
            )) == find_movement(anchors.target_3, anchors.target_1))
        {
            return transformation;
        }
    }

    unreachable!("failure")
}

fn find_movement(a: Point, b: Point) -> Point {
    ((b.0 - a.0), (b.1 - a.1))
}

fn apply_movement(start: Point, movement: Point) -> Point {
    ((start.0 + movement.0), (start.1 + movement.1))
}

fn absolute_position(
    original: &BTreeMap<usize, Point>,
    anchors: Anchors,
    transform: Transform,
    node: usize,
) -> Point {
    let relative = find_movement(
        original.get(&1).unwrap().to_owned(),
        original.get(&node).unwrap().to_owned(),
    );

    let transformed = transform(relative);

    apply_movement(anchors.target_1, transformed)
}

fn build_graph(input: &str) -> Graph {
    // create our graph
    let mut g = Graph::new();

    // parse the input
    let parsed = parse(input);

    // populate our graph with the nodes and edges
    for (node, edges) in parsed {
        g.add_node(node);
        for e in edges {
            // ensure each each has a node
            g.add_node(e);
            // then add the directed edge values
            g.add_edge(node, e);
        }
    }

    g
}

/// Solves the first part of the day-06 puzzle.
fn part1(input: &str) -> usize {
    // create our graph
    let mut g = build_graph(input);

    while g.peek_root_nodes().len() > 1 {
        let leaves = g.pop_leaf_nodes();
        for leaf in leaves {
            g.drop_node(leaf);
        }
    }

    *g.peek_root_nodes().first().unwrap()
}

/// Solves the second part of the day-06 puzzle.
fn part2(input: &str, anchors: Anchors, node: usize) -> Point {
    // create our graph
    let g = build_graph(input);

    let original = g.relative_coordinates();
    let transform = find_transform(&original, anchors);
    absolute_position(&original, anchors, transform, node)
}

/// Executes our puzzle cli.
fn main() {
    match env::args().nth(1).as_deref() {
        Some("1") => println!("{}", part1(INPUT)),
        Some("2") => println!("{:?}", part2(INPUT, ANCHORS, TARGET_NODE)),
        None => {
            println!("part 1: {}", part1(INPUT));
            println!("part 2: {:?}", part2(INPUT, ANCHORS, TARGET_NODE));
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
    7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3
    ";

    fn test_graph(sample: &str) -> Graph {
        let mut graph = Graph::new();

        for (node, edges) in parse(sample) {
            graph.add_node(node);
            for edge in edges {
                graph.add_node(edge);
                graph.add_edge(node, edge);
            }
        }

        graph
    }

    #[rstest]
    #[case::sample(SAMPLE, BTreeSet::from([2, 3, 4, 7]))]
    fn finds_corners(#[case] input: &str, #[case] expected: BTreeSet<usize>) {
        let graph = test_graph(input);

        assert_eq!(graph.peek_leaf_nodes(), expected);
    }

    #[rstest]
    #[case::from_4(SAMPLE, 4, BTreeMap::from([
        (1, 1),
        (2, 2),
        (3, 2),
        (4, 0),
        (5, 3),
        (6, 2),
        (7, 4),
        (8, 3),
        (9, 1),
    ]))]
    #[case::from_6(SAMPLE, 6, BTreeMap::from([
        (1, 1),
        (2, 2),
        (3, 2),
        (4, 2),
        (5, 1),
        (6, 0),
        (7, 2),
        (8, 1),
        (9, 1),
    ]))]
    fn calculates_distances_from_corner(
        #[case] input: &str,
        #[case] from: usize,
        #[case] expected: BTreeMap<usize, usize>,
    ) {
        let graph = test_graph(input);

        assert_eq!(graph.distances(from), expected);
    }

    fn sample_relative_positions() -> BTreeMap<usize, Point> {
        BTreeMap::from([
            (1, (0, 1)),
            (2, (2, 0)),
            (3, (0, 2)),
            (4, (0, 0)),
            (5, (2, 1)),
            (6, (1, 1)),
            (7, (2, 2)),
            (8, (1, 2)),
            (9, (1, 0)),
        ])
    }

    fn sample_anchors() -> Anchors {
        Anchors {
            target_1: (11, 20),
            target_2: (10, 22),
            target_3: (12, 20),
        }
    }

    #[rstest]
    #[case::light_4(4, (0, 0))]
    #[case::light_9(9, (1, 0))]
    #[case::light_2(2, (2, 0))]
    #[case::light_1(1, (0, 1))]
    #[case::light_6(6, (1, 1))]
    #[case::light_5(5, (2, 1))]
    #[case::light_3(3, (0, 2))]
    #[case::light_8(8, (1, 2))]
    #[case::light_7(7, (2, 2))]
    fn calculates_coordinates_from_reference(#[case] node: usize, #[case] expected: Point) {
        let graph = test_graph(SAMPLE);
        let positions = graph.coordinates_from_reference(4, 2, 3, 3);

        assert_eq!(positions[&node], expected);
    }

    #[rstest]
    #[case::relative_to_light_2((2, -1), (-1, 2))]
    #[case::relative_to_light_3((0, 1), (1, 0))]
    fn finds_sample_transform(
        #[case] original_displacement: Point,
        #[case] expected_displacement: Point,
    ) {
        let original = sample_relative_positions();
        let transform = find_transform(&original, sample_anchors());

        assert_eq!(transform(original_displacement), expected_displacement);
    }

    #[rstest]
    #[case::light_1(1, (11, 20))]
    #[case::light_2(2, (10, 22))]
    #[case::light_3(3, (12, 20))]
    #[case::light_4(4, (10, 20))]
    #[case::light_6(6, (11, 21))]
    #[case::light_7(7, (12, 22))]
    fn calculates_sample_absolute_positions(#[case] node: usize, #[case] expected: Point) {
        let original = sample_relative_positions();
        let anchors = sample_anchors();
        let transform = find_transform(&original, anchors);

        assert_eq!(
            absolute_position(&original, anchors, transform, node),
            expected
        );
    }

    #[rstest]
    #[case::light_7(7, (12, 22))]
    fn solves_sample_using_graph_coordinates(#[case] node: usize, #[case] expected: Point) {
        let original = test_graph(SAMPLE).relative_coordinates();
        let anchors = sample_anchors();
        let transform = find_transform(&original, anchors);

        assert_eq!(
            absolute_position(&original, anchors, transform, node),
            expected
        );
    }

    #[rstest]
    #[case::sample(SAMPLE, 6)]
    fn part1_samples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case::sample(
        SAMPLE,
        Anchors{
            target_1: (11,20),
            target_2: (10,22),
            target_3: (12,20),
        },
        7,
        (12,22))]
    fn part2_samples(
        #[case] input: &str,
        #[case] anchors: Anchors,
        #[case] node: usize,
        #[case] expected: Point,
    ) {
        assert_eq!(part2(input, anchors, node), expected);
    }
}
