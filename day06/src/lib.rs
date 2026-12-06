extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::{HashMap, HashSet};

type NodeId = u32;
type EdgeDistance = usize;
type CoordPrim = i64;
type GridIndex = (CoordPrim, CoordPrim);
type Graph = UnGraph<NodeId, ()>;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]

fn build_graph(string_list: &Vec<String>) -> Graph {
    let mut edges = vec![];
    for line in string_list {
        let (source, targets) = line.split_once("-").unwrap();
        let s_node: NodeId = source.parse().unwrap();
        for target in targets.split(",") {
            let t_node: NodeId = target.parse().unwrap();
            info!("{}, {} parsed", s_node, t_node);
            edges.push((s_node, t_node));
        }
    }

    // Can't use from_edges as it assumes an index 0 exists
    // and I don't want to reorder all the data.
    let mut graph = Graph::new_undirected();
    let mut ids: HashMap<NodeId, NodeIndex> = HashMap::new();
    for edge in edges {
        let a = *ids.entry(edge.0).or_insert_with(|| graph.add_node(edge.0));
        let b = *ids.entry(edge.1).or_insert_with(|| graph.add_node(edge.1));
        graph.add_edge(a, b, ());
    }

    return graph;
}

// find the shortest distance to each other node, take the max
fn eccentricity(graph: &Graph, start: NodeIndex) -> EdgeDistance {
    // Assume all distances are 1
    let edge_d: EdgeDistance = 1;
    let distances = dijkstra(graph, start, None, |_| edge_d);
    info!("Distances: {:?}", distances);
    return *distances.values().max().unwrap();
}

// "eccentricity", find distance to each other node, the lowest is the center
// Use BFS
fn find_center(graph: &Graph) -> NodeId {
    let mut eccentricities: Vec<(NodeIndex, EdgeDistance)> = vec![];

    for node in graph.node_indices() {
        let ecc = eccentricity(graph, node);
        info!("node: {:?}, ecc: {}", node, ecc);
        eccentricities.push((node, ecc));
    }

    let radius: usize = eccentricities.iter().map(|(_, e)| *e).min().unwrap();
    let centers: Vec<NodeIndex> = eccentricities
        .into_iter()
        .filter_map(|(node, e)| (e == radius).then_some(node))
        .collect();
    let center = centers[0];
    return graph[center];
}

/// Find center of graph of grid
/// ```
/// let vec1: Vec<String> = vec![
///     "7-8","6-9,8","1-4,6","5-7,6,2","9-2,4","3-1","8-3"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day06::puzzle_a(&vec1), 6);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> NodeId {
    let graph = build_graph(string_list);
    return find_center(&graph);
}

// Puts the graph on an arbitrary grid
fn extract_grid_rows(graph: &Graph) -> Vec<Vec<NodeIndex>> {
    let is_adjacent = |a: NodeIndex, b: NodeIndex| graph.neighbors(a).any(|n| n == b);

    // Choose any node with 2 points as top left corner. We can then treat the solution as a rotation.
    let top_left = graph
        .node_indices()
        .find(|&n| graph.neighbors(n).count() == 2)
        .expect("No corner node found");

    let mut top_row = vec![top_left];
    let mut current = top_left;
    // Get the neighbors that don't have 4 neighbors - they are the rest of this row.
    while let Some(next) = graph
        .neighbors(current)
        .find(|&n| graph.neighbors(n).count() < 4 && !top_row.contains(&n))
    {
        top_row.push(next);
        current = next;
        // We are at another corner, done
        if graph.neighbors(next).count() == 2 {
            break;
        }
    }

    let mut rows = vec![top_row.clone()];
    // we don't need a full clone here
    let mut seen: HashSet<NodeIndex> = top_row.iter().copied().collect();
    let row_steps = top_row.len() - 1;

    let mut prev_row = top_row;
    // Generate the rest of the rows.
    for _ in 0..row_steps {
        let mut next_row = Vec::with_capacity(prev_row.len());
        // If you think of moving down, there should be one neighbor we haven't seen from the edge of the last row
        // So that becomees first here.
        let first = graph
            .neighbors(prev_row[0])
            .find(|n| !seen.contains(n))
            .expect("Missing next row start");
        seen.insert(first);
        next_row.push(first);

        // We want to check that this is a complete row.
        for &above in &prev_row[1..] {
            let prev_in_row = *next_row.last().unwrap();
            let cell = graph
                .neighbors(prev_in_row)
                .find(|&n| !seen.contains(&n) && is_adjacent(n, above))
                .expect("Missing grid cell");
            seen.insert(cell);
            next_row.push(cell);
        }

        rows.push(next_row.clone());
        prev_row = next_row;
    }

    return rows;
}

// Lookup the row, column of the given id.
fn grid_index_of(id: NodeId, graph: &Graph, rows: &[Vec<NodeIndex>]) -> GridIndex {
    for (r, row) in rows.iter().enumerate() {
        for (c, &idx) in row.iter().enumerate() {
            if graph[idx] == id {
                return (r as CoordPrim, c as CoordPrim);
            }
        }
    }
    // N/A for this case
    panic!("Failed to find");
}

// Math helper functions
fn sub(a: (CoordPrim, CoordPrim), b: (CoordPrim, CoordPrim)) -> (CoordPrim, CoordPrim) {
    return (a.0 - b.0, a.1 - b.1);
}

fn add(a: (CoordPrim, CoordPrim), b: (CoordPrim, CoordPrim)) -> (CoordPrim, CoordPrim) {
    return (a.0 + b.0, a.1 + b.1);
}

fn det2(a: (CoordPrim, CoordPrim), b: (CoordPrim, CoordPrim)) -> CoordPrim {
    return a.0 * b.1 - a.1 * b.0;
}

fn scale(v: (CoordPrim, CoordPrim), factor: CoordPrim) -> (CoordPrim, CoordPrim) {
    return (v.0 * factor, v.1 * factor);
}

/// Align graph to grid, then lookup grid
/// ```
/// let vec1: Vec<String> = vec![
///     "7-8","6-9,8","1-4,6","5-7,6,2","9-2,4","3-1","8-3"
/// ].iter().map(|s| s.to_string()).collect();
/// let coords = vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
/// assert_eq!(day06::puzzle_b(&vec1, 7, &coords), (12, 22));
/// ```
pub fn puzzle_b(
    string_list: &Vec<String>,
    node_lookup: NodeId,
    coords: &Vec<(NodeId, GridIndex)>,
) -> (CoordPrim, CoordPrim) {
    let graph = build_graph(string_list);
    let rows = extract_grid_rows(&graph);

    // Cramer's rule compares area ratios to generate a vector
    // Think of it as: To get to target, we need to move some amount of 1 vector, and some amount of another
    // (Step A, Step B), which become weights.
    // These weights are "how big a parallelogram the target makes with the other direction, divded by both together"
    // With my lack of ability to visualize, this is very hard to understand, but the math checks out.
    // another way to think of it: Cross-multiplication with two unknown multiplers

    // Find where each anchor node and the target node sit in (row, col) grid coordinates.
    let anchor1_grid = grid_index_of(coords[0].0, &graph, &rows);
    let anchor2_grid = grid_index_of(coords[1].0, &graph, &rows);
    let anchor3_grid = grid_index_of(coords[2].0, &graph, &rows);
    let target_grid = grid_index_of(node_lookup, &graph, &rows);

    // Measure grid-step offsets relative to anchor 1 as the local grid origin.
    let step_to_anchor2 = sub(anchor2_grid, anchor1_grid);
    let step_to_anchor3 = sub(anchor3_grid, anchor1_grid);
    let step_to_target = sub(target_grid, anchor1_grid);

    // Use Cramer's rule on the 2x2 grid-step system to find the weights
    // basis_det is the signed area of the parallelogram formed by the steps, and is needed
    // to translate back to the real world
    let basis_det = det2(step_to_anchor2, step_to_anchor3);

    let anchor2_weight_num = det2(step_to_target, step_to_anchor3);
    let anchor3_weight_num = det2(step_to_anchor2, step_to_target);

    // Convert to real world offsets
    let world_offset_anchor1 = coords[0].1;
    let world_offset_anchor2 = sub(coords[1].1, world_offset_anchor1);
    let world_offset_anchor3 = sub(coords[2].1, world_offset_anchor1);

    // Combine the scaled world offsets and divide by `basis_det` to complete
    // Cramer's rule, then add anchor 1's world position to get the final coordinate.
    let scaled_world_offset = add(
        scale(world_offset_anchor2, anchor2_weight_num),
        scale(world_offset_anchor3, anchor3_weight_num),
    );
    let target_world = add(
        world_offset_anchor1,
        (
            scaled_world_offset.0 / basis_det,
            scaled_world_offset.1 / basis_det,
        ),
    );

    return (target_world.0, target_world.1);
}
