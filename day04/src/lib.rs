extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
#[derive(Debug, Copy, Clone, PartialEq)]
enum Colors {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
    UNKNOWN,
}

impl Colors {
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::RED),
            'o' => Some(Self::ORANGE),
            'y' => Some(Self::YELLOW),
            'g' => Some(Self::GREEN),
            'b' => Some(Self::BLUE),
            'v' => Some(Self::VIOLET),
            '?' => Some(Self::UNKNOWN),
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
            Self::UNKNOWN => '?',
        }
    }
}

fn convert_input(string_list: &Vec<String>) -> Vec<Vec<Colors>> {
    return string_list
        .iter()
        .map(|x| x.chars().map(|c| Colors::from_char(c).unwrap()).collect())
        .collect();
}

fn instructions(colors: &Vec<Colors>) -> Vec<Colors> {
    for possible_len in 1..=colors.len() {
        // take substring
        let mut instructions = colors[0..possible_len].to_vec();
        let mut working = true;
        // go over each item in colors
        for i in 0..colors.len() {
            let pos = i % possible_len;
            // If in our subset we have unknown, we are just going to try and set it to another value from the original
            // Its possible we will still have an unknown, but in that case, we can think of it as having any other value
            if instructions[pos] == Colors::UNKNOWN {
                instructions[pos] = colors[i];
            }
            // If we don't match the original and the original is not unknown, abandon.
            if instructions[pos] != colors[i] && colors[i] != Colors::UNKNOWN {
                working = false;
                break;
            }
        }
        if working {
            info!("Found {:?}", instructions.iter().map(|i| i.to_char()));
            return instructions.to_vec();
        }
    }
    info!("Failed to find a valid answer");
    return vec![];
}

/// Read barcode colors, replace ? with whatever is convienent.
/// ```
/// let vec1: Vec<String> = vec![
///     "o??v???y"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day04::puzzle_a(&vec1), 5);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> usize {
    let barcodes = convert_input(string_list);
    return barcodes.iter().map(|x| instructions(x).len()).sum();
}

/// Treat as one line instead
/// ```
/// let vec1: Vec<String> = vec![
///     "rro??","?g","?g???","??r?????","??g?","??","yy?v?o","???v","b?g??","?y??v?or","????r?o","??","?????","?r??v?r"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day04::puzzle_b(&vec1), 16);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> usize {
    let barcodes = convert_input(string_list);
    // Our solution is fast enough we can just flatten it.
    let one_code = barcodes.into_iter().flatten().collect();
    return instructions(&one_code).len();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["??bg?v??"].iter().map(|s| s.to_string()).collect();
        let expected = 4;
        assert_eq!(puzzle_a(&vec1), expected);

        let vec1: Vec<String> = vec!["??b?????"].iter().map(|s| s.to_string()).collect();
        let expected = 1;
        assert_eq!(puzzle_a(&vec1), expected);

        let vec1: Vec<String> = vec![
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let expected = 16;
        assert_eq!(puzzle_a(&vec1), expected);
    }
}
