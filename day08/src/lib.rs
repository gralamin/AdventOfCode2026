extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type InputLen = usize;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]

fn parse(inputs: &Vec<String>) -> (String, InputLen, InputLen) {
    let seed_input = &inputs[0];
    let start_input = &inputs[1];
    let length_input = &inputs[2];

    let (_, seed) = seed_input.split_once(" ").unwrap();
    info!("Parsed seed: {}", seed);
    let (_, start_str) = start_input.split_once(": ").unwrap();
    let start: InputLen = start_str.parse().unwrap();
    let (_, length_str) = length_input.split_once(": ").unwrap();
    let length: InputLen = length_str.parse().unwrap();

    return (seed.to_string(), start, length);
}

fn substring(input: &str, start: InputLen, len: InputLen) -> String {
    // This is so stupid I need to manually add this
    return input.chars().skip(start).take(len).collect();
}

fn generate_to(seed: &str, needed_len: InputLen) -> String {
    let mut result = seed.clone().to_string();
    let mut step = 1;
    while result.len() < needed_len {
        info!("{} - {:?}", step, result);
        let end = substring(&result, step - 1, step);
        let reversed: String = end.chars().rev().collect();
        result.push_str(&reversed);
        step += 1;
    }
    return result;
}

/// Follow the seed generation up to a certain size, then extract substring
/// ```
/// let vec1: Vec<String> = vec![
///     "Seed: abcde","Password start: 60","Password length: 8"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day08::puzzle_a(&vec1), "dceacbed");
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> String {
    let (seed, start, length) = parse(string_list);
    let needed_len = start + length;
    let phrase = generate_to(&seed, needed_len);
    let substring = substring(&phrase, start - 1, length);
    return substring.to_string();
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day08::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_to() {
        let seed = "abcde";

        // check equal
        let expected = "abcdeacbedccaedebcaecdebcaaccdebc";
        let needed_len = expected.len();
        assert_eq!(generate_to(seed, needed_len), expected);

        // check if 1 more then length
        let seed = "abcde";
        let expected = "abcdeacbedccaedebcaecdebcaaccdebc";
        let len_check = "abcdeacbedccaedebcaecdebcaa";
        let needed_len = len_check.len();
        assert_eq!(generate_to(seed, needed_len), expected);
    }
}
