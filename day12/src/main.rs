use day12::load;
use day12::puzzle_a;
use day12::puzzle_b;

fn main() {
    colog::init();
    let filename = "input";
    let lines = load(filename).lines().map(|s| s.to_string()).collect();

    let value = puzzle_a(&lines, 8);
    println!("Answer to 1st question: {}", value);
}
