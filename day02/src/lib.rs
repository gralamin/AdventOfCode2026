extern crate filelib;

use std::collections::HashMap;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum WayPoint {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl WayPoint {
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::RED),
            'o' => Some(Self::ORANGE),
            'y' => Some(Self::YELLOW),
            'g' => Some(Self::GREEN),
            'b' => Some(Self::BLUE),
            'v' => Some(Self::VIOLET),
            _ => None,
        }
    }

    fn to_char(self) -> char {
        match self {
            Self::RED => 'r',
            Self::ORANGE => 'o',
            Self::YELLOW => 'y',
            Self::GREEN => 'g',
            Self::BLUE => 'b',
            Self::VIOLET => 'v',
        }
    }
}

fn move_waypoints(start: WayPoint, end: WayPoint) -> usize {
    let order = vec![
        WayPoint::RED,
        WayPoint::ORANGE,
        WayPoint::YELLOW,
        WayPoint::GREEN,
        WayPoint::BLUE,
        WayPoint::VIOLET,
    ];
    // red to orange -> 1 move
    // orange to red -> 5 move
    let start_index = order.iter().position(|&x| x == start).unwrap();
    let end_index = order.iter().position(|&x| x == end).unwrap();
    if end_index > start_index {
        return end_index - start_index;
    } else {
        return order.len() - start_index + end_index;
    }
}

/// Read input as instructions following repeating pattern.
/// ```
/// let vec1: Vec<String> = vec![
///     "obbvb"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day02::puzzle_a(&vec1), 16);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> usize {
    let input = string_list.first().unwrap();
    let start = WayPoint::RED;
    let mut cur = start;
    let mut distance = 0;
    for i in input.chars() {
        let ins = WayPoint::from_char(i).unwrap();
        info!("i {} -> Parsed {:?}, back is {}", i, ins, ins.to_char());
        distance += move_waypoints(cur, ins);
        cur = ins;
    }
    return distance;
}

fn find_distance_order() -> HashMap<WayPoint, Vec<WayPoint>> {
    let order = vec![
        WayPoint::RED,
        WayPoint::ORANGE,
        WayPoint::YELLOW,
        WayPoint::GREEN,
        WayPoint::BLUE,
        WayPoint::VIOLET,
    ];
    let mut map = HashMap::new();
    for color in order.clone() {
        let mut cur_order: Vec<(WayPoint, usize)> = order
            .clone()
            .iter()
            .map(|&x| (x, move_waypoints(color, x)))
            .collect();
        cur_order.sort_by(|a, b| b.1.cmp(&a.1));
        let entry = cur_order.iter().map(|x| x.0).collect();
        info!("{:?} -> {:?}", color, entry);
        map.insert(color, entry);
    }
    return map;
}

fn reorder_input(
    start: WayPoint,
    i: &str,
    distance_order: HashMap<WayPoint, Vec<WayPoint>>,
) -> Vec<WayPoint> {
    let mut new_order: Vec<WayPoint> = vec![];
    let mut current = start;
    let waypoints: Vec<WayPoint> = i.chars().map(|i| WayPoint::from_char(i).unwrap()).collect();
    let mut counts: HashMap<WayPoint, usize> = HashMap::new();
    for w in waypoints.clone() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let default: usize = 0;
    while new_order.len() < waypoints.len() {
        let order: Vec<WayPoint> = distance_order.get(&current).unwrap().to_vec();
        info!(
            "Looking for next item for {:?}, from {:?}, using order {:?}",
            current, counts, order
        );
        let next: WayPoint = *order
            .iter()
            .find(|c| *counts.get(c).unwrap_or(&default) > 0)
            .unwrap();
        *counts.get_mut(&next).unwrap() -= 1;
        current = next;
        new_order.push(current);
    }
    info!("Reordered: {:?}", new_order);
    return new_order;
}

/// Rearrange the input to maximize distance
/// ```
/// let vec1: Vec<String> = vec![
///     "rybryb"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day02::puzzle_b(&vec1), 32);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> usize {
    let input = string_list.first().unwrap();
    let start = WayPoint::RED;
    let mut cur = start;
    let mut distance = 0;
    let distance_order = find_distance_order();
    let reordered_input = reorder_input(start, input, distance_order);

    for ins in reordered_input {
        distance += move_waypoints(cur, ins);
        cur = ins;
    }
    return distance;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["roygbv"].iter().map(|s| s.to_string()).collect();
        assert_eq!(puzzle_a(&vec1), 11);

        let vec2: Vec<String> = vec!["vbgyor"].iter().map(|s| s.to_string()).collect();
        assert_eq!(puzzle_a(&vec2), 30);

        let vec3: Vec<String> = vec!["vvvvvv"].iter().map(|s| s.to_string()).collect();
        assert_eq!(puzzle_a(&vec3), 35);
    }

    #[test]
    fn test_move_waypoints() {
        assert_eq!(move_waypoints(WayPoint::RED, WayPoint::ORANGE), 1);
        assert_eq!(move_waypoints(WayPoint::ORANGE, WayPoint::RED), 5);
    }

    #[test]
    fn test_puzzle_b() {
        let vec1: Vec<String> = vec!["vrvbvg"].iter().map(|s| s.to_string()).collect();
        assert_eq!(puzzle_b(&vec1), 33);

        let vec2: Vec<String> = vec!["groovyyoyo"].iter().map(|s| s.to_string()).collect();
        assert_eq!(puzzle_b(&vec2), 55);

        let vec3: Vec<String> = vec!["roygbvroygbvroygbv"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(puzzle_b(&vec3), 103);
    }
}
