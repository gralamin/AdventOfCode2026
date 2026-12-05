extern crate filelib;

type InputNum = i32;
pub use filelib::load_no_blanks;
use itertools::Itertools;
use std::collections::{HashSet, VecDeque};

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
#[derive(Debug, Copy, Clone, PartialEq)]
enum Operations {
    Num(InputNum),
    Mult(InputNum),
    Div(InputNum),
    Replace(InputNum, InputNum),
    Oct,
    Backspace,
}

impl Operations {
    fn operate(self, cur: InputNum) -> InputNum {
        let result: InputNum = match self {
            Self::Num(i) => {
                let cur_result: InputNum;
                if cur == 0 {
                    cur_result = i;
                } else {
                    let base: InputNum = 10;
                    cur_result = cur * base.pow(i.ilog10() + 1) + i;
                }
                cur_result
            }
            Self::Mult(i) => i * cur,
            Self::Div(i) => cur / i,
            Self::Replace(a, b) => {
                let string_rep: String = cur.to_string();
                let a_str = format!("{}", a);
                let b_str = format!("{}", b);
                string_rep.replace(&a_str, &b_str).parse().unwrap()
            }
            Self::Oct => format!("{:o}", cur).parse().unwrap(),
            Self::Backspace => {
                let mut cur_result = 0;
                if cur != 0 && cur.ilog10() != 0 {
                    cur_result = cur / 10;
                }
                cur_result
            }
        };
        info!("Cur {} Op: {:?} -> {}", cur, self, result);
        return result;
    }
}

fn parse_operations(string_list: &Vec<String>) -> Vec<Operations> {
    let mut result = vec![];
    let parts = string_list[0].split(" ");
    for init_part in parts {
        let part = init_part.replace(&['[', ']'], "");
        if part == "oct" {
            result.push(Operations::Oct);
            continue;
        }
        if part == "bksp" {
            result.push(Operations::Backspace);
            continue;
        }
        if part.contains("-") {
            let (a, b) = part.split_once("->").unwrap();
            let a_input: InputNum = a.parse().unwrap();
            let b_input: InputNum = b.parse().unwrap();
            result.push(Operations::Replace(a_input, b_input));
            continue;
        }
        //Check if it starts with a * / next
        if part.starts_with("*") {
            let i: InputNum = part.replace("*", "").parse().unwrap();
            result.push(Operations::Mult(i));
            continue;
        }
        if part.starts_with("/") {
            let i: InputNum = part.replace("/", "").parse().unwrap();
            result.push(Operations::Div(i));
            continue;
        }
        let i: InputNum = part.parse().unwrap();
        result.push(Operations::Num(i));
    }
    return result;
}

/// Find all values that we could press with some complination of three buttons from the list
/// ```
/// let vec1: Vec<String> = vec![
///     "[9] [*9] [/2] [1->9] [oct] [bksp]"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day05::puzzle_a(&vec1), 4268);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> InputNum {
    let mut seen_values = HashSet::new();
    let ops = parse_operations(string_list);
    info!("Parsed: {:?}", ops);
    for k in 1..=3.min(ops.len()) {
        // Cannot use permutations because we can press the buttons again
        // We want "multi_cartesian_product"
        let iterators = std::iter::repeat(ops.iter().copied()).take(k);
        for permutation in iterators.multi_cartesian_product() {
            info!("Trying: {:?}", permutation);
            let mut value = 0;
            for op in permutation {
                value = op.operate(value);
            }
            info!("Result: {}", value);
            seen_values.insert(value);
        }
    }
    return seen_values.into_iter().sum();
}

fn bfs_button_presses(ops: &Vec<Operations>, value: InputNum) -> HashSet<InputNum> {
    let mut visited: HashSet<InputNum> = HashSet::new();
    let mut seen_values: HashSet<InputNum> = HashSet::new();
    let mut queue: VecDeque<InputNum> = VecDeque::new();
    let four_digit_max = 9999;

    visited.insert(value);
    queue.push_back(value);

    while let Some(current) = queue.pop_front() {
        for &op in ops {
            let next = op.operate(current);
            // 4 digit maximum
            if next > four_digit_max {
                continue;
            }

            seen_values.insert(next);

            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }
    return seen_values;
}

/// Max 4 digits, press every possible button multiple times
/// ```
/// let vec1: Vec<String> = vec![
///     "[9] [*9] [/2] [1->9] [oct] [bksp]"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day05::puzzle_b(&vec1), 35332647);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> InputNum {
    let ops = parse_operations(string_list);
    let results = bfs_button_presses(&ops, 0);
    return results.into_iter().sum();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_num() {
        let num = Operations::Num(5);
        assert_eq!(num.operate(0), 5);
        assert_eq!(num.operate(1234), 12345);
    }

    #[test]
    fn test_operation_mult() {
        let mult = Operations::Mult(5);
        assert_eq!(mult.operate(0), 0);
        assert_eq!(mult.operate(12), 60);
    }

    #[test]
    fn test_operation_div() {
        let div = Operations::Div(7);
        assert_eq!(div.operate(118), 16);
        assert_eq!(div.operate(16), 2);
    }

    #[test]
    fn test_operation_replace() {
        let replace = Operations::Replace(1, 8);
        assert_eq!(replace.operate(101), 808);
        let replace = Operations::Replace(0, 8);
        assert_eq!(replace.operate(0), 8);
    }

    #[test]
    fn test_operation_oct() {
        let oct = Operations::Oct;
        assert_eq!(oct.operate(123), 173);
        assert_eq!(oct.operate(173), 255);
    }

    #[test]
    fn test_operation_bksp() {
        let bksp = Operations::Backspace;
        assert_eq!(bksp.operate(26), 2);
        assert_eq!(bksp.operate(2), 0);
        assert_eq!(bksp.operate(0), 0);
    }
}
