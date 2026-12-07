use day07::load_no_blanks;
use day07::puzzle_a;
use day07::puzzle_b;

fn main() {
    colog::init();
    let filename = "input";
    let lines = load_no_blanks(filename);

    let value = puzzle_a(&lines);
    println!("Answer to 1st question: {},{}", value.0, value.1);

    let value_b = puzzle_b(&lines);
    println!("Answer to 2nd question: {},{}", value_b.0, value_b.1);
}
