use day01::load_as_ints;
use day01::puzzle_a;
use day01::puzzle_b;

fn main() {
    colog::init();
    let filename = "input";
    let lines = load_as_ints(filename);

    let value = puzzle_a(&lines);
    println!("Answer to 1st question: {}", value);

    let value_b = puzzle_b(&lines);
    println!("Answer to 2nd question: {}", value_b);
}
