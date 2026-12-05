extern crate filelib;

type InputNum = i32;
pub use filelib::load_no_blanks;
use std::collections::HashSet;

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
        let result = match self {
            Self::Num(i) => {
                if cur == 0 {
                    return i;
                }
                let base: InputNum = 10;
                return cur * base.pow(i.ilog10() + 1) + i;
            }
            Self::Mult(i) => i * cur,
            Self::Div(i) => cur / i,
            Self::Replace(a, b) => {
                let string_rep: String = cur.to_string();
                let a_str = format!("{}", a);
                let b_str = format!("{}", b);
                return string_rep.replace(&a_str, &b_str).parse().unwrap();
            }
            Self::Oct => format!("{:o}", cur).parse().unwrap(),
            Self::Backspace => {
                if cur == 0 {
                    return 0;
                } else if cur.ilog10() == 0 {
                    return 0;
                }
                return cur / 10;
            }
        };
        info!("Cur {} Op: {:?} -> {}", cur, self, result);
        return result;
    }
}

/// Follow operations, tracking each distinct number along the way.
/// ```
/// let vec1: Vec<String> = vec![
///     "[9] [*9] [/2] [1->9] [oct] [bksp]"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day05::puzzle_a(&vec1), 4268);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> u32 {
    return 0;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day05::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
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
