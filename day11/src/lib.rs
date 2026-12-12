extern crate filelib;

pub use filelib::load_no_blanks;
type DataType = i64;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

#[derive(Debug, Copy, Clone, PartialEq)]
enum GreaterOrLessThan {
    GreaterThan,
    LessThan,
}

impl GreaterOrLessThan {
    fn eval(self, first: DataType, second: DataType) -> bool {
        return match self {
            Self::GreaterThan => first > second,
            Self::LessThan => first < second,
        };
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Argument {
    Primitive(DataType),
    Register,
}

#[derive(Debug, Clone, PartialEq)]
enum Operation {
    Conditional(Box<Operation>, Argument, GreaterOrLessThan, Argument),
    Add(Argument, Argument),
    Subtract(Argument, Argument),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct VirtualComputer {
    register: DataType,
}

impl VirtualComputer {
    fn new(acc: DataType) -> Self {
        return Self { register: acc };
    }

    fn follow_instruction(&mut self, instruction: Operation) {
        let old_value = self.register;
        let duplicate = instruction.clone();
        match instruction {
            Operation::Conditional(operation_box, first_arg, greater_less, second_arg) => {
                let condition_first_value: DataType = match first_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                let condition_second_value: DataType = match second_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                if greater_less.eval(condition_first_value, condition_second_value) {
                    self.follow_instruction(*operation_box);
                }
            }
            Operation::Add(first_arg, second_arg) => {
                let first_value: DataType = match first_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                let second_value: DataType = match second_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                self.register = first_value + second_value;
            }
            Operation::Subtract(first_arg, second_arg) => {
                let first_value: DataType = match first_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                let second_value: DataType = match second_arg {
                    Argument::Primitive(value) => value,
                    Argument::Register => self.register,
                };
                self.register = first_value - second_value;
            }
        }
        info!("{} -> {} from {:?}", old_value, self.register, duplicate);
    }
}

fn parse_argument(s: &str) -> Argument {
    if s == "acc" {
        return Argument::Register;
    }
    let d: DataType = s.parse().unwrap();
    return Argument::Primitive(d);
}

fn parse_basic_instruction(s: &str) -> Operation {
    if s.contains(" + ") {
        let (arg_one_str, arg_two_str) = s.split_once(" + ").unwrap();
        return Operation::Add(parse_argument(arg_one_str), parse_argument(arg_two_str));
    }
    let (arg_one_str, arg_two_str) = s.split_once(" - ").unwrap();
    return Operation::Subtract(parse_argument(arg_one_str), parse_argument(arg_two_str));
}

fn parse_instructions(string_list: &Vec<String>) -> Vec<Operation> {
    let mut operations = vec![];

    for line in string_list {
        // discard `acc=` since it doesn't change
        let (_, operation_string) = line.split_once(" = ").unwrap();
        if operation_string.contains("if") {
            let (base_instruction_string, conditional_string) =
                operation_string.split_once(" if ").unwrap();
            let base_instruction = parse_basic_instruction(base_instruction_string);
            let box_ins = Box::new(base_instruction);
            let greater_less: GreaterOrLessThan;
            let (arg_one_str, arg_two_str);
            if conditional_string.contains(" < ") {
                greater_less = GreaterOrLessThan::LessThan;
                (arg_one_str, arg_two_str) = conditional_string.split_once(" < ").unwrap();
            } else {
                greater_less = GreaterOrLessThan::GreaterThan;
                (arg_one_str, arg_two_str) = conditional_string.split_once(" > ").unwrap();
            }
            let arg_one = parse_argument(arg_one_str);
            let arg_two = parse_argument(arg_two_str);
            operations.push(Operation::Conditional(
                box_ins,
                arg_one,
                greater_less,
                arg_two,
            ));
        } else {
            operations.push(parse_basic_instruction(operation_string));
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
    let start_acc = 2026;
    let instructions = parse_instructions(string_list);
    let mut computer = VirtualComputer::new(start_acc);
    for ins in instructions {
        computer.follow_instruction(ins);
    }
    return computer.register;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day11::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> DataType {
    return 0;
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
        let conditional_instruction =
            Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let condition_box = Box::new(conditional_instruction);
        let instruction = Operation::Conditional(
            condition_box,
            Argument::Register,
            GreaterOrLessThan::GreaterThan,
            Argument::Primitive(10),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2011);

        // > fail
        let conditional_instruction =
            Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let condition_box = Box::new(conditional_instruction);
        let instruction = Operation::Conditional(
            condition_box,
            Argument::Register,
            GreaterOrLessThan::GreaterThan,
            Argument::Primitive(2999),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2011);

        // < pass
        let conditional_instruction =
            Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let condition_box = Box::new(conditional_instruction);
        let instruction = Operation::Conditional(
            condition_box,
            Argument::Register,
            GreaterOrLessThan::LessThan,
            Argument::Primitive(5000),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2001);

        // < fail
        let conditional_instruction =
            Operation::Subtract(Argument::Register, Argument::Primitive(10));
        let condition_box = Box::new(conditional_instruction);
        let instruction = Operation::Conditional(
            condition_box,
            Argument::Register,
            GreaterOrLessThan::LessThan,
            Argument::Primitive(10),
        );
        virtual_computer.follow_instruction(instruction);
        assert_eq!(virtual_computer.register, 2001);
    }
}
