extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]


/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(template::puzzle_a(&vec1), 0);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> u32 {
    return 0;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(template::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

/// Delete this after starting on puzzle_a.
/// ```
/// let vec1: Vec<u32> = vec![];
/// let vec2: Vec<u32> = vec![1];
/// assert_eq!(template::coverage_workaround(&vec1), 1);
/// assert_eq!(template::coverage_workaround(&vec2), 2);
/// ```
pub fn coverage_workaround(a: &Vec<u32>) -> u32 {
    if a.len() == 0 {
        info!("Example logging of {:?}", a);
        return 1;
    } else {
        return 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["7,1", "11,1", "11,7", "9,7", "9,5", "2,5", "2,3", "7,3"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 0;
        assert_eq!(puzzle_a(&vec1), expected);
    }
}