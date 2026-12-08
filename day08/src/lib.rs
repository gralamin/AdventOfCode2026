extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type InputLen = usize;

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
    let mut result = seed.to_string();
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

fn generate_nth_char(seed: &str, needed_len: InputLen) -> String {
    let seed_len = seed.len();
    if needed_len < seed_len {
        return substring(&seed, needed_len, 1);
    }

    // We need to find the "triangle number"
    let mut needed_step = 0;

    // This is from triangle number on wikipedia
    // https://en.wikipedia.org/wiki/Triangular_number
    while needed_step * (needed_step + 1) / 2 + seed_len <= needed_len {
        needed_step += 1;
    }
    // Need the 0 based position within the created block.
    /*

    String indices:   0   1   2   3   4 | 5   6   7 | 8   9  10
                     +------------------+-----------+-----------+
                     |   seed (5)       | step 1,2  | block j=3 |
                     +------------------+-----------+-----------+
                                                      ^   ^   ^
    `offset` values:                                  0   1   2

    Example: target at index 9 -> offset = 9 - 8 = 1 (2nd char of block 3)
    */
    let offset = needed_len - ((needed_step - 1) * needed_step / 2 + seed_len);

    // We need to find the index in the previous stpep string we are copying from
    // in step j, we have (j - 1) through to (2j - 2). So 2 * needed_step - 2 is the
    // characters from the previous step
    // Subtracting offset gives us the position
    /*
    Prior string indices:   0   1   2   3   4   5   6   7
                                   [--- slice (len j=3) ---]
                                    ^   ^   ^
    slice internal pos:             0   1   2
    rev output (`offset`):          2   1   0   <-- reversed when appended to block j=3

    Formula: new_postion = (j - 1) + ((j - 1) - offset) = 2*j - 2 - offset

    With j = 3:  offset = 0  -->  new_postion = 4  (index 4)
                 offset = 1  -->  new_postion = 3  (index 3)
                 offset = 2  -->  new_postion = 2  (index 2)
    */
    let new_position = (needed_step - 1) + ((needed_step - 1) - offset);

    return generate_nth_char(seed, new_position);
}

/// Slightly bigger, do we need to optimize? YES.
/// At this point we are quite likely to be "within" a phrase, so lets try
/// generating characters directly
/// ```
/// let vec1: Vec<String> = vec![
///     "Seed: abcde","Password start: 60","Password length: 8"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day08::puzzle_b(&vec1), "edebcaac");
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> String {
    let length_adjustment = 100000000000000;
    let (seed, start, length) = parse(string_list);
    let adjusted_start = length_adjustment + start - 1;
    let needed_len = adjusted_start + length;
    let mut result = "".to_string();
    for c in adjusted_start..needed_len {
        info!("Generating char {}, so far: {:?}", c, result);
        result.push_str(&generate_nth_char(&seed, c));
    }
    return result;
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
