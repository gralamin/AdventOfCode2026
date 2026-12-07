extern crate filelib;

pub use filelib::load_no_blanks;
use gridlib::GridCoordinateInf;
use std::collections::{HashMap, VecDeque};

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type GridLoc = GridCoordinateInf<i32>;

#[derive(Debug, Clone, PartialEq)]
enum InputCoords {
    Coord(Label, GridLoc),
    Offset(Label, GridLoc, Label),
    Between(Label, Label, Label),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Label {
    value: String,
}

impl Label {
    fn new(s: &str) -> Self {
        let str = s.to_string();
        return Self { value: str };
    }
}

fn parse(string_list: &Vec<String>) -> Vec<InputCoords> {
    let mut result = vec![];
    for s in string_list {
        if s.contains("at") {
            // coordinate one
            let (label, coords_string) = s.split_once(" is at ").unwrap();
            let (x_str, y_str) = coords_string.split_once(",").unwrap();
            let x = x_str.parse().unwrap();
            let y = y_str.parse().unwrap();
            let coord = GridLoc::new(x, y);
            result.push(InputCoords::Coord(Label::new(label), coord));
            continue;
        }
        if s.contains("from") {
            // Offset
            let (label, rest) = s.split_once(" is ").unwrap();
            let (coords_string, other_label) = rest.split_once(" from ").unwrap();
            let (x_str, y_str) = coords_string.split_once(",").unwrap();
            let x = x_str.parse().unwrap();
            let y = y_str.parse().unwrap();
            let coord = GridLoc::new(x, y);
            result.push(InputCoords::Offset(
                Label::new(label),
                coord,
                Label::new(other_label),
            ));
            continue;
        }
        // Between
        let (label, rest) = s.split_once(" is between ").unwrap();
        let (between1, between2) = rest.split_once(" and ").unwrap();

        result.push(InputCoords::Between(
            Label::new(label),
            Label::new(between1),
            Label::new(between2),
        ));
    }
    return result;
}

fn input_to_sparse_map(inputs: &Vec<InputCoords>) -> HashMap<Label, GridLoc> {
    let mut result: HashMap<Label, GridLoc> = HashMap::new();
    let mut queue: VecDeque<(usize, &InputCoords)> = VecDeque::new();
    let start_len = inputs.len();
    for input in inputs {
        queue.push_back((start_len, input));
    }
    let mut first_count = inputs.len();
    while let Some((old_len, cur)) = queue.pop_front() {
        let cur_len = queue.len() + 1; // Treat us as still on the queue
        info!("Processing: {:?} ({} - {})", cur, old_len, cur_len);
        if cur_len == old_len {
            if first_count > 0 {
                // We may be in first go through
                // just remove from count
                first_count -= 1;
            } else {
                // Prune this branch
                info!("Discarding");
                continue;
            }
        }
        match cur {
            InputCoords::Coord(label, coord) => {
                // map directly
                result.insert(label.clone(), *coord);
            }
            InputCoords::Offset(label, offset, other_label) => {
                // Check if we have the offset
                if result.contains_key(other_label) {
                    let coord: GridLoc = *offset + result[other_label];
                    result.insert(label.clone(), coord);
                } else {
                    // Can't do this yet, back on queue
                    queue.push_back((cur_len, cur));
                }
            }
            InputCoords::Between(label, between1, between2) => {
                if result.contains_key(between1) && result.contains_key(between2) {
                    let a_coord = result[between1];
                    let b_coord = result[between2];
                    let coord =
                        GridLoc::new((a_coord.x + b_coord.x) / 2, (a_coord.y + b_coord.y) / 2);
                    result.insert(label.clone(), coord);
                } else {
                    // Can't do this yet, back on queue
                    queue.push_back((cur_len, cur));
                }
            }
        }
    }

    return result;
}

/// Find SHOVEL based on instructions
/// ```
/// let vec1: Vec<String> = vec![
///     "A is at 10606,13707",
///     "B is +17,-161 from A",
///     "C is -91,+60 from D",
///     "E is at 10379,13888",
///     "G is +0,-0 from H",
///     "SHOVEL is between F and C",
///     "F is at 9960,13817",
///     "D is between E and B"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day07::puzzle_a(&vec1), (10185, 13797));
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> (i32, i32) {
    let inputs = parse(string_list);
    let sparse_map = input_to_sparse_map(&inputs);
    let target = Label::new("SHOVEL");
    let coord = sparse_map[&target];
    return (coord.x, coord.y);
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day07::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_sparse_map_simple_cases() {
        let label_a = Label::new("a");
        let label_b = Label::new("b");
        let label_c = Label::new("c");
        let mut inputs = vec![InputCoords::Coord(label_a.clone(), GridLoc::new(1, 5))];
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_a], GridLoc::new(1, 5));

        inputs.push(InputCoords::Offset(
            label_b.clone(),
            GridLoc::new(3, 15),
            label_a.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_b], GridLoc::new(4, 20));

        inputs.push(InputCoords::Between(
            label_c.clone(),
            label_a.clone(),
            label_b.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_c], GridLoc::new(2, 12));
    }

    #[test]
    fn test_input_sparse_map_pruning() {
        let label_a = Label::new("a");
        let label_b = Label::new("b");
        let label_c = Label::new("c");
        let label_d = Label::new("d");
        let mut inputs = vec![InputCoords::Offset(
            label_d.clone(),
            GridLoc::new(3, 15),
            label_a.clone(),
        )];
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 0);

        inputs.push(InputCoords::Between(
            label_c.clone(),
            label_a.clone(),
            label_b.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 0);
    }
}
