extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]

/// Find squares on grid, defined by # chars
/// ```
/// let vec1: Vec<String> = vec![
///     ".##..",".##.#",".....","#.##.","..##."
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day03::puzzle_a(&vec1), 2);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> u32 {
    // Iterate through the puzzle checking locations up to the width or height
    // Only look to the right or down, this prevents double counting
    let static_input = string_list.clone();
    // input is assumed to be a square
    let max_dimension = static_input.len();
    info!("Max dimension: {}", max_dimension);
    let mut count = 0;
    for (y, row) in string_list.iter().enumerate() {
        info!("Checking y: {}", y);
        for (x, c) in row.chars().enumerate() {
            info!("Checking x: {}", x);
            if c != '#' {
                continue;
            }
            let mut cur_v = 1;
            loop {
                if x + cur_v >= max_dimension || y + cur_v >= max_dimension {
                    break;
                }
                if static_input[y].chars().nth(x + cur_v).unwrap_or(' ') != '#' {
                    cur_v += 1;
                    continue;
                }
                if static_input[y + cur_v].chars().nth(x).unwrap_or(' ') != '#' {
                    cur_v += 1;
                    continue;
                }
                if static_input[y + cur_v]
                    .chars()
                    .nth(x + cur_v)
                    .unwrap_or(' ')
                    != '#'
                {
                    cur_v += 1;
                    continue;
                }
                // This is a square!
                info!("Square found at ({},{}) size {}", x, y, cur_v);
                count += 1;
                cur_v += 1;
            }
        }
    }
    return count;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day03::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["#####", "#####", "#####", "#####", "#####"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 30;
        assert_eq!(puzzle_a(&vec1), expected);
    }
}
