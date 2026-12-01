extern crate filelib;

pub use filelib::load_as_ints;
use std::collections::HashMap;

type DataType = i32;
type CountMap = HashMap<DataType, usize>;
type IdResultVec = Vec<(DataType, usize)>;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]

fn count_items(items: &Vec<DataType>) -> CountMap {
    let mut result = CountMap::new();
    for item in items.iter() {
        *result.entry(*item).or_insert(0) += 1;
    }

    return result;
}

fn sort_id_by_count(map: &CountMap) -> IdResultVec {
    let mut result: IdResultVec = map.clone().into_iter().collect();
    result.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    return result;
}

/// Get most frequent numbers (three) and multiply together
/// ```
/// let vec1: Vec<i32> = vec![
///     57,57,55,57,76,78,57,45,43,78,43,76,43,
///     78,57,45,57,76,43,43,76
/// ];
/// assert_eq!(day01::puzzle_a(&vec1), 186276);
/// ```
pub fn puzzle_a(num_list: &Vec<DataType>) -> DataType {
    let map = count_items(&num_list);
    info!("map: {:#?}", map);
    let mut results = sort_id_by_count(&map);
    info!("results: {:#?}", results);
    let most = results.pop().unwrap().0;
    let second_most = results.pop().unwrap().0;
    let third_most = results.pop().unwrap().0;
    return most * second_most * third_most;
}

/// This is the reverse of A
/// ```
/// let vec1: Vec<i32> = vec![
///     57,57,55,57,76,78,57,45,43,78,43,76,43,
///     78,57,45,57,76,43,43,76
/// ];
/// assert_eq!(day01::puzzle_b(&vec1), 193050);
/// ```
pub fn puzzle_b(num_list: &Vec<DataType>) -> DataType {
    let map = count_items(&num_list);
    info!("map: {:#?}", map);
    let mut results = sort_id_by_count(&map);
    results.reverse();
    info!("results: {:#?}", results);
    let most = results.pop().unwrap().0;
    let second_most = results.pop().unwrap().0;
    let third_most = results.pop().unwrap().0;
    return most * second_most * third_most;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_items() {
        let input = vec![1, 2, 3, 4, 2, 3, 4, 3, 4, 4, 5];
        let mut expected = CountMap::new();
        expected.insert(1, 1);
        expected.insert(5, 1);
        expected.insert(2, 2);
        expected.insert(3, 3);
        expected.insert(4, 4);
        assert_eq!(count_items(&input), expected);
    }

    #[test]
    fn test_sort_by_id() {
        let mut input = CountMap::new();
        input.insert(1, 1);
        input.insert(5, 1);
        input.insert(2, 2);
        input.insert(3, 3);
        input.insert(4, 4);
        assert_eq!(
            sort_id_by_count(&input),
            vec![(1, 1), (5, 1), (2, 2), (3, 3), (4, 4)]
        );
    }
}
