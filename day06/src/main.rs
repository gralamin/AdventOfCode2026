use day06::load_no_blanks;
use day06::puzzle_a;
use day06::puzzle_b;

fn main() {
    colog::init();
    let filename = "input";
    let lines = load_no_blanks(filename);

    let value = puzzle_a(&lines);
    println!("Answer to 1st question: {}", value);

    let coords = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let value_b = puzzle_b(&lines, 2026, &coords);
    println!("Answer to 2nd question: {}, {}", value_b.0, value_b.1);
}
