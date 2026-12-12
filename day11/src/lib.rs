extern crate filelib;

pub use filelib::load_no_blanks;
type DataType = i64;
/// Inclusive range of register values: (lowest, highest).
type Interval = (DataType, DataType);

const FULL_INTERVAL: Interval = (DataType::MIN, DataType::MAX);
/// Any interval whose low end is above its high end is empty.
const EMPTY_INTERVAL: Interval = (1, 0);

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Comparison {
    GreaterThan,
    LessThan,
}

impl Comparison {
    fn holds(self, left: DataType, right: DataType) -> bool {
        return match self {
            Self::GreaterThan => left > right,
            Self::LessThan => left < right,
        };
    }

    /// The comparison you get after swapping the two sides (a < b  <=>  b > a),
    /// or after negating both sides.
    fn flipped(self) -> Self {
        match self {
            Self::GreaterThan => Self::LessThan,
            Self::LessThan => Self::GreaterThan,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Argument {
    Primitive(DataType),
    Register,
}

impl Argument {
    /// The concrete value of this argument given the current register contents.
    fn resolve(self, register: DataType) -> DataType {
        return match self {
            Argument::Primitive(value) => value,
            Argument::Register => register,
        };
    }

    /// This argument written as `acc_coefficient * acc + constant`.
    /// Returns (acc_coefficient, constant).
    fn as_linear_term(self) -> (DataType, DataType) {
        return match self {
            Argument::Primitive(value) => (0, value),
            Argument::Register => (1, 0),
        };
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Operation {
    Conditional(Box<Operation>, Argument, Comparison, Argument),
    Add(Argument, Argument),
    Subtract(Argument, Argument),
}

// Needed for part b
impl Operation {
    /// Every register value (as merged intervals) that this operation could
    /// turn into something inside `targets`.
    fn preimages(&self, targets: &Vec<Interval>) -> Vec<Interval> {
        let mut result = vec![];
        match self {
            Operation::Conditional(inner_operation, left, comparison, right) => {
                let (true_low, true_high) = Self::condition_true_range(left, *comparison, right);

                // Condition false: the instruction did nothing, so the register
                // was already inside `targets`.
                let mut false_ranges = vec![];
                if true_low > true_high {
                    false_ranges.push(FULL_INTERVAL);
                } else {
                    if true_low > DataType::MIN {
                        false_ranges.push((DataType::MIN, true_low - 1));
                    }
                    if true_high < DataType::MAX {
                        false_ranges.push((true_high + 1, DataType::MAX));
                    }
                }

                for (false_low, false_high) in false_ranges {
                    result.extend(clip_intervals(targets, false_low, false_high));
                }

                // Condition true: the inner operation ran, so invert it and keep
                // only the candidates for which the condition actually holds.
                if true_low <= true_high {
                    let candidates = inner_operation.preimages(targets);
                    result.extend(clip_intervals(&candidates, true_low, true_high));
                }
                result = merge_intervals(result);
            }
            _ => {
                let (acc_coefficient, constant) = self.basic_linear_form();
                let mapped = targets
                    .iter()
                    .filter_map(|&(low, high)| match acc_coefficient {
                        // output = acc + constant
                        1 => Some((low - constant, high - constant)),
                        // output = constant - acc
                        -1 => Some((constant - high, constant - low)),
                        // output = 2 * acc + constant
                        2 => {
                            // Make sure we don't trucate towards 0, so we need to manually `div_euclid`.
                            let smallest_acc = (low - constant + 1).div_euclid(2); // ceil
                            let largest_acc = (high - constant).div_euclid(2); // floor
                            if smallest_acc <= largest_acc {
                                Some((smallest_acc, largest_acc))
                            } else {
                                None
                            }
                        }
                        _ => panic!("operation {:?} is not invertible", self),
                    })
                    .collect();
                result = merge_intervals(mapped);
            }
        }
        return result;
    }

    /// For a basic (non-conditional) operation, returns
    /// (acc_coefficient, constant) such that output = acc_coefficient * acc + constant.
    fn basic_linear_form(&self) -> (DataType, DataType) {
        match self {
            Operation::Add(first, second) => {
                let (first_coefficient, first_constant) = first.as_linear_term();
                let (second_coefficient, second_constant) = second.as_linear_term();
                (
                    first_coefficient + second_coefficient,
                    first_constant + second_constant,
                )
            }
            Operation::Subtract(first, second) => {
                let (first_coefficient, first_constant) = first.as_linear_term();
                let (second_coefficient, second_constant) = second.as_linear_term();
                (
                    first_coefficient - second_coefficient,
                    first_constant - second_constant,
                )
            }
            Operation::Conditional(..) => panic!("not a basic operation"),
        }
    }

    /// Inclusive range of register values for which `left comparison right` is true.
    /// Returns `EMPTY_INTERVAL` if it is never true and `FULL_INTERVAL` if always true.
    fn condition_true_range(left: &Argument, comparison: Comparison, right: &Argument) -> Interval {
        let (left_coefficient, left_constant) = left.as_linear_term();
        let (right_coefficient, right_constant) = right.as_linear_term();

        // left_coefficient*acc + left_constant  <comparison>  right_coefficient*acc + right_constant
        //   =>   acc_coefficient * acc  <comparison>  bound
        let mut acc_coefficient = left_coefficient - right_coefficient;
        let mut bound = right_constant - left_constant;
        let mut comparison = comparison;
        if acc_coefficient < 0 {
            // Negating both sides flips the direction of the comparison.
            acc_coefficient = -acc_coefficient;
            bound = -bound;
            comparison = comparison.flipped();
        }
        if acc_coefficient == 0 {
            // The register cancels out, so the condition is the same for every value.
            return if comparison.holds(0, bound) {
                FULL_INTERVAL
            } else {
                EMPTY_INTERVAL
            };
        }
        match comparison {
            // coefficient*acc < bound  <=>  acc <= floor((bound-1)/coefficient)
            Comparison::LessThan => (DataType::MIN, (bound - 1).div_euclid(acc_coefficient)),
            // coefficient*acc > bound  <=>  acc >= floor(bound/coefficient) + 1
            Comparison::GreaterThan => (bound.div_euclid(acc_coefficient) + 1, DataType::MAX),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct VirtualComputer {
    register: DataType,
}

impl VirtualComputer {
    fn new(initial_register: DataType) -> Self {
        return Self {
            register: initial_register,
        };
    }

    fn follow_instruction(&mut self, instruction: Operation) {
        let old_register = self.register;
        let instruction_copy = instruction.clone();
        match instruction {
            Operation::Conditional(inner_operation, left, comparison, right) => {
                let left_value = left.resolve(self.register);
                let right_value = right.resolve(self.register);
                if comparison.holds(left_value, right_value) {
                    self.follow_instruction(*inner_operation);
                }
            }
            Operation::Add(first, second) => {
                let first_value = first.resolve(self.register);
                let second_value = second.resolve(self.register);
                self.register = first_value + second_value;
            }
            Operation::Subtract(first, second) => {
                let first_value = first.resolve(self.register);
                let second_value = second.resolve(self.register);
                self.register = first_value - second_value;
            }
        }
        info!(
            "{} -> {} from {:?}",
            old_register, self.register, instruction_copy
        );
    }
}

fn parse_argument(text: &str) -> Argument {
    if text == "acc" {
        return Argument::Register;
    }
    let value: DataType = text.parse().unwrap();
    return Argument::Primitive(value);
}

fn parse_basic_operation(text: &str) -> Operation {
    if text.contains(" + ") {
        let (first_text, second_text) = text.split_once(" + ").unwrap();
        return Operation::Add(parse_argument(first_text), parse_argument(second_text));
    }
    let (first_text, second_text) = text.split_once(" - ").unwrap();
    return Operation::Subtract(parse_argument(first_text), parse_argument(second_text));
}

fn parse_operations(lines: &Vec<String>) -> Vec<Operation> {
    let mut operations = vec![];

    for line in lines {
        // discard `acc =` since the target is always the accumulator
        let (_, operation_text) = line.split_once(" = ").unwrap();
        if operation_text.contains("if") {
            let (basic_operation_text, condition_text) = operation_text.split_once(" if ").unwrap();
            let inner_operation = Box::new(parse_basic_operation(basic_operation_text));
            let comparison: Comparison;
            let (left_text, right_text);
            if condition_text.contains(" < ") {
                comparison = Comparison::LessThan;
                (left_text, right_text) = condition_text.split_once(" < ").unwrap();
            } else {
                comparison = Comparison::GreaterThan;
                (left_text, right_text) = condition_text.split_once(" > ").unwrap();
            }
            operations.push(Operation::Conditional(
                inner_operation,
                parse_argument(left_text),
                comparison,
                parse_argument(right_text),
            ));
        } else {
            operations.push(parse_basic_operation(operation_text));
        }
    }

    return operations;
}

/// Run logistics software starting acc at 2026
/// ```
/// let vec1: Vec<String> = vec![
///     "acc = acc + 48 if acc < 460",
///     "acc = 1538 - acc",
///     "acc = 2109 - acc if acc > 1055",
///     "acc = acc + 513",
///     "acc = acc + -8 if acc > 1554",
///     "acc = 3937 - acc",
///     "acc = 4773 - acc if acc > 2385",
///     "acc = acc + 1 if acc > 2380",
///     "acc = 4765 - acc if acc < 2382",
///     "acc = acc + -1 if acc < 2384",
///     "acc = 4769 - acc if acc < 2385",
///     "acc = acc + -359"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day11::puzzle_a(&vec1), 3545);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> DataType {
    let starting_register = 2026;
    let operations = parse_operations(string_list);
    let mut computer = VirtualComputer::new(starting_register);
    for operation in operations {
        computer.follow_instruction(operation);
    }
    return computer.register;
}

/// Figure out what numbers end up at 2026. We can't try every number.
/// ```
/// let vec1: Vec<String> = vec![
///     "acc = acc + 48 if acc < 460",
///     "acc = 1538 - acc",
///     "acc = 2109 - acc if acc > 1055",
///     "acc = acc + 513",
///     "acc = acc + -8 if acc > 1554",
///     "acc = 3937 - acc",
///     "acc = 4773 - acc if acc > 2385",
///     "acc = acc + 1 if acc > 2380",
///     "acc = 4765 - acc if acc < 2382",
///     "acc = acc + -1 if acc < 2384",
///     "acc = 4769 - acc if acc < 2385",
///     "acc = acc + -359"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day11::puzzle_b(&vec1), 40);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> usize {
    let target_register = 2026;
    let operations = parse_operations(string_list);

    // Work backwards from the target, tracking every register value that
    // could still lead to it.
    let mut possible_starts: Vec<Interval> = vec![(target_register, target_register)];
    for operation in operations.iter().rev() {
        possible_starts = operation.preimages(&possible_starts);
        info!("Possible starts after preimages: {:?}", possible_starts);
    }
    return possible_starts
        .iter()
        .map(|&(low, high)| (high - low + 1) as usize)
        .sum();
}

/// Drop empty intervals, then sort and merge any that overlap or touch.
fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.retain(|&(low, high)| low <= high);
    intervals.sort();
    let mut merged: Vec<Interval> = vec![];
    for (low, high) in intervals {
        match merged.last_mut() {
            Some(previous) if low <= previous.1 + 1 => previous.1 = previous.1.max(high),
            _ => merged.push((low, high)),
        }
    }
    return merged;
}

/// Restrict every interval to `[clip_low, clip_high]`, dropping any that become empty.
fn clip_intervals(
    intervals: &Vec<Interval>,
    clip_low: DataType,
    clip_high: DataType,
) -> Vec<Interval> {
    return intervals
        .iter()
        .map(|&(low, high)| (low.max(clip_low), high.min(clip_high)))
        .filter(|&(low, high)| low <= high)
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_computer() {
        let mut virtual_computer = VirtualComputer::new(2026);

        // Add
        let instruction = Operation::Add(Argument::Primitive(5), Argument::Register);
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2031);

        // Sub
        let instruction = Operation::Subtract(Argument::Register, Argument::Primitive(10));
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2021);

        // > pass
        let inner_operation = Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let instruction = Operation::Conditional(
            Box::new(inner_operation),
            Argument::Register,
            Comparison::GreaterThan,
            Argument::Primitive(10),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2011);

        // > fail
        let inner_operation = Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let instruction = Operation::Conditional(
            Box::new(inner_operation),
            Argument::Register,
            Comparison::GreaterThan,
            Argument::Primitive(2999),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2011);

        // < pass
        let inner_operation = Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let instruction = Operation::Conditional(
            Box::new(inner_operation),
            Argument::Register,
            Comparison::LessThan,
            Argument::Primitive(5000),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2001);

        // < fail
        let inner_operation = Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let instruction = Operation::Conditional(
            Box::new(inner_operation),
            Argument::Register,
            Comparison::LessThan,
            Argument::Primitive(10),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2001);
    }
}
