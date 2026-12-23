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

/// `Point` is an alias for a tuple of (x,y) cartesian coordinate values.
type Point = (i64, i64);

/// `Anchors` are reference points which allow for transformation to be determined to apply relative cartesian point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anchors {
    target_1: Point,
    target_2: Point,
    target_3: Point,
}

/// parse converts the following input formats into (node, (edge ids)) tuples used to build our graph
/// `node-edge` =>               (`node_id`, (`edge_id`))
/// `node-edge,edge` =>          (`node_id`, (`edge_id`, `edge_id`))
fn parse(input: &str) -> Vec<(NodeID, Vec<NodeID>)> {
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

/// `NodeID` is an alias for usize to make it easier to understand when a reference is to the ID (label) of a `Node`.
type NodeID = usize;

/// `Distance` is an alias for a usize to make it easier to understand when a value refers to a distance between Nodes.
type Distance = usize;

/// `Count` is an alias for usize because we made way too much usage of `usize` and it got impossible to read.
type Count = usize;

/// `Node` is a basic Node in a graph theory. It has inbound and outbound edges, but the directions don't matter.
struct Node {
    // unique numeric ID of the Node
    // unused - but useful for reasoning through this.
    #[expect(dead_code)]
    label: NodeID,

    // Set of node labels that this node has out outbound edge to
    out_edges: BTreeSet<NodeID>, // idea: is there a way to express that there can only be 4 potential entries?

    // Set of `Node` labels that this node has an inbound edge from
    in_edges: BTreeSet<NodeID>, // idea: is there a way to express that there can only be 4 potential entries?

                                // idea: is there a way to express that the sum of out and in edges can only sum to 4?
                                // i suppose you accomplish this through a function signature that does validation and returns a result
}

impl Node {
    /// creates a new node
    fn new(label: NodeID) -> Self {
        Node {
            label,
            out_edges: BTreeSet::new(),
            in_edges: BTreeSet::new(),
        }
    }

    /// stores an inbound edge id on the node
    fn add_inbound(&mut self, from: NodeID) {
        self.in_edges.insert(from);
    }

    /// removes an inbound edge id
    fn remove_inbound(&mut self, from: NodeID) {
        self.in_edges.remove(&from);
    }

    /// stores an outbound edge id on the node
    fn add_outbound(&mut self, to: NodeID) {
        self.out_edges.insert(to);
    }

    /// removes an outbound edge id
    fn remove_outbound(&mut self, to: NodeID) {
        self.out_edges.remove(&to);
    }

    /// how many edges connect to this Node
    fn len(&self) -> Count {
        self.in_edges.len() + self.out_edges.len()
    }

    /// returns an iterator of the neighboring Nodes with an edge to this Node
    fn neighbors(&self) -> impl Iterator<Item = NodeID> {
        self.out_edges.union(&self.in_edges).copied()
    }
}

/// `Graph` stores as gaph based on a unique `NodeID` key in a Btree, as well
/// as keeping count of unique `Counts` and their associate `Node` ids
struct Graph {
    // key: count value, value: set of Node labels belonging to the count
    counts: BTreeMap<Count, BTreeSet<NodeID>>,

    // key: node label, value: the Node itself
    nodes: BTreeMap<NodeID, Node>,
}

impl Graph {
    /// initializes an empty graph.
    fn new() -> Self {
        Graph {
            counts: BTreeMap::new(),
            nodes: BTreeMap::new(),
        }
    }

    /// inserts a new node into the graph with an initial count entry of 0
    /// this call is idempotent and safe
    fn add_node(&mut self, label: NodeID) {
        if let Vacant(e) = self.nodes.entry(label) {
            e.insert(Node::new(label));
            self.counts.entry(0).or_default().insert(label);
        }
    }

    /// `add_edge` stores the key-based edge values in the underlying `Node` and
    /// handles all the bookkeeping for edge counts and `Node` edge key storing
    fn add_edge(&mut self, from: NodeID, to: NodeID) {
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
    fn drop_node(&mut self, node: NodeID) {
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

    /// `pop_corners` is a destructive operation and pops the corners from the graph.
    fn pop_corners(&mut self) -> BTreeSet<NodeID> {
        self.counts.pop_first().expect("graph is empty").1
    }

    /// `corners` returns a reference to the current corners of the graph.
    fn corners(&self) -> &BTreeSet<NodeID> {
        self.counts.get(&2).expect("no corners")
    }

    /// `root` returns a reference to the Set of "root" values which have 4 edges
    fn root(&self) -> &BTreeSet<NodeID> {
        self.counts.last_key_value().expect("graph is empty").1
    }

    /// `move_count` adjusts the edge count frequency tracking of a given node id
    /// a zero `new` value is not inserted, as we only care to track active edges
    /// when a node is removed from the graph, it no longer has any edges
    fn move_count(&mut self, label: NodeID, old: Count, new: Count) {
        if let Some(bucket) = self.counts.get_mut(&old) {
            bucket.remove(&label);
            if bucket.is_empty() {
                self.counts.remove(&old);
            }
        }
        // don't add a new entry for 0, only counts >= 1 allowed.
        if new > 0 {
            self.counts.entry(new).or_default().insert(label);
        }
    }

    /// `distances` performs a breadth first search across the `Graph` starting at the given `Node` id
    /// and stores the distance to that Node at each node visit.
    fn distances(&self, from: NodeID) -> BTreeMap<NodeID, Distance> {
        // initialize our map of visited nodes from our starting node
        let mut distances = BTreeMap::from([(from, 0)]);
        // initialize our queue from the starting node
        let mut queue = VecDeque::from([from]);

        // breadth first search across neighboring nodes
        while let Some(node) = queue.pop_front() {
            let distance = distances[&node];

            // iterate over every neighbor of the current node
            for neighbor in self.nodes[&node].neighbors() {
                // if we haven't yuet visited this node
                if let Vacant(entry) = distances.entry(neighbor) {
                    // then add it to visted with a distance 1 greater than the current nodes distance
                    entry.insert(distance + 1);
                    // and add it to our queue to visit its neighbors
                    queue.push_back(neighbor);
                }
            }
        }

        distances
    }

    /// `relative_coordinates` uses the corners of a square graph system to create a relative set
    /// of cartesian points for each node in the graph.
    fn relative_coordinates(&self) -> BTreeMap<NodeID, Point> {
        let corners = self.corners();
        assert_eq!(corners.len(), 4);

        let corner_a = corners.first().unwrap().to_owned();
        let da = self.distances(corner_a);
        // max_dist lets us determine the opposite corner of A
        let max_dist = da.values().max().unwrap();
        // extent == n-1, where n == length of the side of our square
        let extent = max_dist / 2;

        // neighboring_corners are the corners which share a side of the square with A
        let neighboring_corners: Vec<NodeID> = corners
            .iter()
            // only the neighboring corners will have a distance equal to the extent.
            // the opposite corner from A will greater than the extent.
            .filter(|corner| da[corner] == extent)
            .copied()
            .collect();

        // there must be exactly 2 neighboring corners or we don't actually have a square
        assert_eq!(neighboring_corners.len(), 2);
        let corner_b = neighboring_corners.first().unwrap().to_owned();
        let corner_c = neighboring_corners.last().unwrap().to_owned();

        self.coordinates_from_reference(corner_a, corner_b, corner_c, extent)
    }

    /// `coordinates_from_reference` translates the graph into a map of `<node_id, coordiante>`
    /// for each coordinate in the graph.
    ///
    /// It takes in reference corner values (a,b,c) where the omitted d corner would be the opposite to a
    /// as well as the extent of the square input, where extent == n-1, and n == length of the sides of the square.
    fn coordinates_from_reference(
        &self,
        a: NodeID,
        b: NodeID,
        c: NodeID,
        extent: Distance,
    ) -> BTreeMap<NodeID, Point> {
        let da = self.distances(a);
        let db = self.distances(b);
        let dc = self.distances(c);
        let extent = extent as i64; // we need to cast this to an i64 for math computation

        // loop every every node in the graph
        self.nodes
            .keys()
            .map(|&node| {
                let dist_a = da[&node] as i64;
                let dist_b = db[&node] as i64;
                let dist_c = dc[&node] as i64;

                // then compute its (x,y) coordinates from the reference corners (a,b,c) using manhattan distance
                let x = (dist_a + extent - dist_b) / 2;
                let y = (dist_a + extent - dist_c) / 2;

                // then return a tupe of (node_id, coordinate)
                (node, (x, y))
            })
            .collect() // and collect that into a BTreeMap
    }
}

/// `find_transform` takes in relative cartesian coordinates and arnchor values, then finds the transformation
/// that can be applied to satisfy the target anchor points, if any. Otherwise returns an error.
fn find_transform(
    original: &BTreeMap<NodeID, Point>,
    anchors: Anchors,
) -> Result<Transform, String> {
    // candidates is all potential types of rotational and reflection transformations that could be applied
    let candidates: [Transform; 8] = [
        // Rotations
        |(x, y)| (x, y),   // 0°
        |(x, y)| (-y, x),  // 90°
        |(x, y)| (-x, -y), // 180°
        |(x, y)| (y, -x),  // 270°
        // Reflections
        |(x, y)| (-x, y),  // reflect across Y axis
        |(x, y)| (x, -y),  // reflect across X axis
        |(x, y)| (y, x),   // relfect across current quadrent
        |(x, y)| (-y, -x), // reflect into opposite quadrent
    ];

    // check every transformation
    for transformation in candidates {
        // only accept when:
        // 1. the transformation's resulting displacement once applied to the relative displacement of 2 -> 1
        //     is equal to the absolute displacement anchor target 2 -> anchor target 1
        // and
        // 2. the transformation's resulting displacement once applied to the relative displacement of 3 -> 1
        //     is also equal to the absolute displacement anchor target 3 -> anchor target 1
        if (transformation(displacement(original[&2], original[&1]))
            == displacement(anchors.target_2, anchors.target_1))
            && (transformation(displacement(original[&3], original[&1]))
                == displacement(anchors.target_3, anchors.target_1))
        {
            return Ok(transformation);
        }
    }

    // otherwise our anchor values were invalid
    Err(format!("No transformation can satisfy {anchors:?}"))
}

/// A signed `(x, y)` offset between two points.
///
/// Unlike a [`Point`], a displacement describes movement rather than
/// an absolute location.
type Displacement = (i64, i64);

/// `Transform` is a function that returns the point when a displacement transformation (a rotation or reflection)
/// is applied to a given Point.
type Transform = fn(Displacement) -> Displacement;

/// Returns the displacement needed to move from `from` to `to`.
fn displacement(from: Point, to: Point) -> Displacement {
    ((to.0 - from.0), (to.1 - from.1))
}

/// Applies `movement` to `start`, returning the resulting point.
fn apply_displacement(start: Point, movement: Displacement) -> Point {
    ((start.0 + movement.0), (start.1 + movement.1))
}

/// `absolute_position` takes in the original refernce coordinates,
/// a valid set of target anchor coordinates, a valid transformation to apply which satisfied the associated anchors,
/// and a target `NodeID`.
/// The resulting `Point` is the absolute coordinates of the given `NodeID` when the transformation is applied.
fn absolute_position(
    original: &BTreeMap<NodeID, Point>,
    anchors: Anchors,
    transform: Transform,
    node: NodeID,
) -> Point {
    let relative = displacement(
        original.get(&1).unwrap().to_owned(),
        original.get(&node).unwrap().to_owned(),
    );

    let transformed = transform(relative);

    apply_displacement(anchors.target_1, transformed)
}

/// `build_graph` assembles the graph from the given input.
/// Lacks validation that the graph is in fact square.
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
fn part1(input: &str) -> NodeID {
    // create our graph
    let mut g = build_graph(input);

    while g.root().len() > 1 {
        let leaves = g.pop_corners();
        for leaf in leaves {
            g.drop_node(leaf);
        }
    }

    *g.root()
        .first()
        .expect("no value remained - maybe not square?")
}

/// Solves the second part of the day-06 puzzle.
fn part2(input: &str, anchors: Anchors, target_node: NodeID) -> Point {
    // create our graph
    let g = build_graph(input);

    // get the original relative coordinates
    let original = g.relative_coordinates();
    // determine the coordinate transformation
    let transform = find_transform(&original, anchors).expect("invalid anchors");
    // then apply to get the absolute coordinate for the given target_node and return it
    absolute_position(&original, anchors, transform, target_node)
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

    #[rstest]
    #[case::sample(SAMPLE, BTreeSet::from([2, 3, 4, 7]))]
    fn finds_corners(#[case] input: &str, #[case] expected: BTreeSet<NodeID>) {
        let graph = build_graph(input);

        assert_eq!(graph.corners(), &expected);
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
        #[case] from: NodeID,
        #[case] expected: BTreeMap<NodeID, Distance>,
    ) {
        let graph = build_graph(input);

        assert_eq!(graph.distances(from), expected);
    }

    fn sample_relative_positions() -> BTreeMap<NodeID, Point> {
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

    const SAMPLE_REFERENCE: (NodeID, NodeID, NodeID, Distance) = (4, 2, 3, 2);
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
    fn calculates_coordinates_from_reference(#[case] node: NodeID, #[case] expected: Point) {
        let graph = build_graph(SAMPLE);
        let (a, b, c, extent) = SAMPLE_REFERENCE;
        let positions = graph.coordinates_from_reference(a, b, c, extent);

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
        let transform = find_transform(&original, sample_anchors()).unwrap();

        assert_eq!(transform(original_displacement), expected_displacement);
    }

    #[rstest]
    #[case::light_1(1, (11, 20))]
    #[case::light_2(2, (10, 22))]
    #[case::light_3(3, (12, 20))]
    #[case::light_4(4, (10, 20))]
    #[case::light_6(6, (11, 21))]
    #[case::light_7(7, (12, 22))]
    fn calculates_sample_absolute_positions(#[case] node: NodeID, #[case] expected: Point) {
        let original = sample_relative_positions();
        let anchors = sample_anchors();
        let transform = find_transform(&original, anchors).unwrap();

        assert_eq!(
            absolute_position(&original, anchors, transform, node),
            expected
        );
    }

    #[rstest]
    #[case::light_7(7, (12, 22))]
    fn solves_sample_using_graph_coordinates(#[case] node: NodeID, #[case] expected: Point) {
        let original = build_graph(SAMPLE).relative_coordinates();
        let anchors = sample_anchors();
        let transform = find_transform(&original, anchors).unwrap();

        assert_eq!(
            absolute_position(&original, anchors, transform, node),
            expected
        );
    }

    #[rstest]
    #[case::sample(SAMPLE, 6)]
    fn part1_samples(#[case] input: &str, #[case] expected: NodeID) {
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
        #[case] node: NodeID,
        #[case] expected: Point,
    ) {
        assert_eq!(part2(input, anchors, node), expected);
    }
}
