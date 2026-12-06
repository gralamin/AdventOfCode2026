extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::HashMap;

type NodeId = u32;
type EdgeDistance = usize;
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

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day06::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /*
    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["7,1", "11,1", "11,7", "9,7", "9,5", "2,5", "2,3", "7,3"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 0;
        assert_eq!(puzzle_a(&vec1), expected);
    }*/
}
