extern crate filelib;

pub use filelib::load_no_blanks;
use gridlib::GridCoordinateInf;
use std::collections::{HashMap, VecDeque};

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type IntPrim = i32;
type GridLoc = GridCoordinateInf<IntPrim>;

#[derive(Debug, Clone, PartialEq)]
enum InputCoords {
    Coord(Label, GridLoc),
    Offset(Label, GridLoc, Label),
    Between(Label, Label, Label),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Label {
    value: String,
}

impl Label {
    fn new(s: &str) -> Self {
        let str = s.to_string();
        return Self { value: str };
    }
}

fn parse(string_list: &Vec<String>) -> Vec<InputCoords> {
    let mut result = vec![];
    for s in string_list {
        if s.contains("at") {
            // coordinate one
            let (label, coords_string) = s.split_once(" is at ").unwrap();
            let (x_str, y_str) = coords_string.split_once(",").unwrap();
            let x = x_str.parse().unwrap();
            let y = y_str.parse().unwrap();
            let coord = GridLoc::new(x, y);
            result.push(InputCoords::Coord(Label::new(label), coord));
            continue;
        }
        if s.contains("from") {
            // Offset
            let (label, rest) = s.split_once(" is ").unwrap();
            let (coords_string, other_label) = rest.split_once(" from ").unwrap();
            let (x_str, y_str) = coords_string.split_once(",").unwrap();
            let x = x_str.parse().unwrap();
            let y = y_str.parse().unwrap();
            let coord = GridLoc::new(x, y);
            result.push(InputCoords::Offset(
                Label::new(label),
                coord,
                Label::new(other_label),
            ));
            continue;
        }
        // Between
        let (label, rest) = s.split_once(" is between ").unwrap();
        let (between1, between2) = rest.split_once(" and ").unwrap();

        result.push(InputCoords::Between(
            Label::new(label),
            Label::new(between1),
            Label::new(between2),
        ));
    }
    return result;
}

fn handle_offset(
    label: &Label,
    offset: &GridLoc,
    other_label: &Label,
    attempts_left: usize,
    start_attempts: usize,
    old_len: usize,
    cur_len: usize,
    queue: &mut VecDeque<(usize, usize, InputCoords)>,
    result: &mut HashMap<Label, GridLoc>,
) {
    // Straight forward logic
    if result.contains_key(other_label) {
        let coord: GridLoc = *offset + result[other_label];
        result.insert(label.clone(), coord);
        return;
    }

    // Reverse logic, this is a second entry that we need to reverse to get a value
    if result.contains_key(label) {
        let base_coord = result[label];
        let coord: GridLoc = base_coord - *offset;
        result.insert(label.clone(), coord);
        return;
    }

    // Requeue cases
    if cur_len == old_len {
        if attempts_left > 0 {
            // No change since last seen, drop attempt count
            queue.push_back((
                cur_len,
                attempts_left - 1,
                InputCoords::Offset(label.clone(), offset.clone(), other_label.clone()),
            ));
        } else {
            info!("Discarding");
        }
    } else {
        // len is different, reset attempts
        queue.push_back((
            cur_len,
            start_attempts,
            InputCoords::Offset(label.clone(), offset.clone(), other_label.clone()),
        ));
    }
}

fn handle_between(
    label: &Label,
    between1: &Label,
    between2: &Label,
    attempts_left: usize,
    start_attempts: usize,
    old_len: usize,
    cur_len: usize,
    queue: &mut VecDeque<(usize, usize, InputCoords)>,
    result: &mut HashMap<Label, GridLoc>,
) {
    // Straight forward case
    if result.contains_key(between1) && result.contains_key(between2) {
        let a_coord = result[between1];
        let b_coord = result[between2];
        let coord = GridLoc::new((a_coord.x + b_coord.x) / 2, (a_coord.y + b_coord.y) / 2);
        result.insert(label.clone(), coord);
        return;
    }

    // What if we need to find between2?
    if result.contains_key(between1) && result.contains_key(label) {
        // x = bx+ax / 2
        // 2x = bx+ax
        // 2x-bx = ax
        let label_coord = result[label];
        let a_coord = result[between1];
        let coord = GridLoc::new(label_coord.x * 2 - a_coord.x, label_coord.y * 2 - a_coord.y);
        result.insert(between2.clone(), coord);
        return;
    }

    // What if we need to find between1?
    if result.contains_key(between2) && result.contains_key(label) {
        let label_coord = result[label];
        let a_coord = result[between2];
        let coord = GridLoc::new(label_coord.x * 2 - a_coord.x, label_coord.y * 2 - a_coord.y);
        result.insert(between1.clone(), coord);
        return;
    }

    // Can't do anything with this, requeue
    if cur_len == old_len {
        if attempts_left > 0 {
            // No change since last seen, drop attempt count
            queue.push_back((
                cur_len,
                attempts_left - 1,
                InputCoords::Between(label.clone(), between1.clone(), between2.clone()),
            ));
        } else {
            info!("Discarding");
        }
    } else {
        // len is different, reset attempts
        queue.push_back((
            cur_len,
            start_attempts,
            InputCoords::Between(label.clone(), between1.clone(), between2.clone()),
        ));
    }
}

fn input_to_sparse_map(inputs: &Vec<InputCoords>) -> HashMap<Label, GridLoc> {
    let mut result: HashMap<Label, GridLoc> = HashMap::new();
    let mut queue: VecDeque<(usize, usize, InputCoords)> = VecDeque::new();
    let start_len = inputs.len();
    let start_attempts = 5;
    for input in inputs {
        queue.push_back((start_len, start_attempts, input.clone()));
    }
    while let Some((old_len, attempts_left, cur)) = queue.pop_front() {
        let cur_len = queue.len() + 1; // Treat us as still on the queue
        info!("Processing: {:?} ({} - {})", cur, old_len, cur_len);
        match cur {
            InputCoords::Coord(label, coord) => {
                // map directly
                result.insert(label.clone(), coord);
            }
            InputCoords::Offset(label, offset, other_label) => {
                handle_offset(
                    &label,
                    &offset,
                    &other_label,
                    attempts_left,
                    start_attempts,
                    old_len,
                    cur_len,
                    &mut queue,
                    &mut result,
                );
            }
            InputCoords::Between(label, between1, between2) => {
                handle_between(
                    &label,
                    &between1,
                    &between2,
                    attempts_left,
                    start_attempts,
                    old_len,
                    cur_len,
                    &mut queue,
                    &mut result,
                );
            }
        }
    }

    return result;
}

/// Find SHOVEL based on instructions
/// ```
/// let vec1: Vec<String> = vec![
///     "A is at 10606,13707",
///     "B is +17,-161 from A",
///     "C is -91,+60 from D",
///     "E is at 10379,13888",
///     "G is +0,-0 from H",
///     "SHOVEL is between F and C",
///     "F is at 9960,13817",
///     "D is between E and B"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day07::puzzle_a(&vec1), (10185, 13797));
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> (IntPrim, IntPrim) {
    let inputs = parse(string_list);
    let sparse_map = input_to_sparse_map(&inputs);
    let target = Label::new("SHOVEL");
    let coord = sparse_map[&target];
    return (coord.x, coord.y);
}

/// Solves a linear system `a * x = b` using Gaussian elimination with partial pivoting
/// and back-substitution.
/// We will leave any free variables as None to avoid confusion.
fn gaussian_elimination(
    mut coefficiencts: Vec<Vec<f64>>,
    mut constants: Vec<f64>,
) -> Vec<Option<f64>> {
    let equation_count = coefficiencts.len();
    let basically_zero = 1e-9;

    let unknown_count = coefficiencts[0].len();

    let mut pivots: Vec<(usize, usize)> = Vec::new(); // (row, col)
    let mut current_row = 0;

    for col_index in 0..unknown_count {
        if current_row >= equation_count {
            break;
        }

        // Find pivot row with largest magnitude in `col`
        let mut best_row = None;
        let mut best_val = basically_zero;
        for potential_row in current_row..equation_count {
            let magnitude = coefficiencts[potential_row][col_index].abs();
            if magnitude > best_val {
                best_val = magnitude;
                best_row = Some(potential_row);
            }
        }

        let Some(pivot_row) = best_row else {
            continue;
        };

        coefficiencts.swap(current_row, pivot_row);
        constants.swap(current_row, pivot_row);

        let pivot_value = coefficiencts[current_row][col_index];
        // Normalize pivot row, turns out you can use &mut here, thanks internet!
        for cell in &mut coefficiencts[current_row][col_index..unknown_count] {
            *cell /= pivot_value;
        }
        constants[current_row] /= pivot_value;

        // Eliminate above & below pivot
        for target_row in 0..equation_count {
            if target_row == current_row {
                continue;
            }
            let elimination_factor = coefficiencts[target_row][col_index];
            if elimination_factor.abs() > basically_zero {
                for cur_col in col_index..unknown_count {
                    coefficiencts[target_row][cur_col] -=
                        elimination_factor * coefficiencts[current_row][cur_col];
                }
            }
            constants[target_row] -= elimination_factor * constants[current_row];
        }
        pivots.push((current_row, col_index));
        current_row += 1;
    }

    // Back-substitution for rows where all remaining non-zero columns are determined
    let mut solution: Vec<Option<f64>> = vec![None; unknown_count];
    for &(pivot_row, pivot_col) in pivots.iter().rev() {
        let mut remaining_constant = constants[pivot_row];
        let mut depends_on_unresolved_var = false;

        for cur_col in (pivot_col + 1)..unknown_count {
            let coeff = coefficiencts[pivot_row][cur_col];
            if coeff.abs() > basically_zero {
                if let Some(known_value) = solution[cur_col] {
                    remaining_constant -= coeff * known_value;
                } else {
                    depends_on_unresolved_var = true;
                }
            }
        }

        if !depends_on_unresolved_var {
            solution[pivot_col] = Some(remaining_constant);
        }
    }
    return solution;
}

fn solve_with_gaussian_elimination(clues: &Vec<InputCoords>) -> HashMap<Label, GridLoc> {
    // Assign each unique label a column index
    let mut label_to_column: HashMap<Label, usize> = HashMap::new();
    let mut column_to_label: Vec<Label> = Vec::new();

    let mut register_label = |label: &Label| -> usize {
        if let Some(&column) = label_to_column.get(label) {
            column
        } else {
            let column = column_to_label.len();
            label_to_column.insert(label.clone(), column);
            column_to_label.push(label.clone());
            column
        }
    };

    for clue in clues {
        match clue {
            InputCoords::Coord(target, _) => {
                register_label(target);
            }
            InputCoords::Offset(target, _, anchor) => {
                register_label(target);
                register_label(anchor);
            }
            InputCoords::Between(midpoint, endpoint_a, endpoint_b) => {
                register_label(midpoint);
                register_label(endpoint_a);
                register_label(endpoint_b);
            }
        }
    }

    let total_labels = column_to_label.len();
    let mut system_rows: Vec<Vec<f64>> = Vec::with_capacity(clues.len());
    let mut x_targets: Vec<f64> = Vec::with_capacity(clues.len());
    let mut y_targets: Vec<f64> = Vec::with_capacity(clues.len());

    for clue in clues {
        let mut equation = vec![0.0; total_labels];
        match clue {
            // target = known_coord
            InputCoords::Coord(target, known_coord) => {
                let target_col = label_to_column[target];
                equation[target_col] = 1.0;
                system_rows.push(equation);
                x_targets.push(known_coord.x as f64);
                y_targets.push(known_coord.y as f64);
            }
            // target - anchor = delta
            InputCoords::Offset(target, delta, anchor) => {
                let target_col = label_to_column[target];
                let anchor_col = label_to_column[anchor];
                equation[target_col] += 1.0;
                equation[anchor_col] -= 1.0;
                system_rows.push(equation);
                x_targets.push(delta.x as f64);
                y_targets.push(delta.y as f64);
            }
            // 2 * midpoint - endpoint_a - endpoint_b = 0
            InputCoords::Between(midpoint, endpoint_a, endpoint_b) => {
                let midpoint_col = label_to_column[midpoint];
                let endpoint_a_col = label_to_column[endpoint_a];
                let endpoint_b_col = label_to_column[endpoint_b];
                equation[midpoint_col] += 2.0;
                equation[endpoint_a_col] -= 1.0;
                equation[endpoint_b_col] -= 1.0;
                system_rows.push(equation);
                x_targets.push(0.0);
                y_targets.push(0.0);
            }
        }
    }

    let solved_x = gaussian_elimination(system_rows.clone(), x_targets);
    let solved_y = gaussian_elimination(system_rows, y_targets);

    let mut resolved_coords = HashMap::new();
    for (column, label) in column_to_label.into_iter().enumerate() {
        if let (Some(coord_x), Some(coord_y)) = (solved_x[column], solved_y[column]) {
            resolved_coords.insert(
                label,
                GridLoc::new(coord_x.round() as IntPrim, coord_y.round() as IntPrim),
            );
        }
    }

    return resolved_coords;
}

/// Solve for X instead. This is trickier as its a system of equations
/// instead of being its own clue. Reverse label doesn't work,
/// Looks like its a series of linear equations we need to solve.
/// ```
/// let vec1: Vec<String> = vec![
///     "A is at 10606,13707",
///     "B is +17,-161 from A",
///     "C is -91,+60 from D",
///     "E is at 10379,13888",
///     "G is +0,-0 from H",
///     "X is at 9960,13817",
///     "D is between E and B"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day07::puzzle_b(&vec1), (9960, 13817));
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> (i32, i32) {
    let inputs = parse(string_list);
    let sparse_map = solve_with_gaussian_elimination(&inputs);
    let target = Label::new("X");
    let coord = sparse_map[&target];
    return (coord.x, coord.y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_sparse_map_simple_cases() {
        let label_a = Label::new("a");
        let label_b = Label::new("b");
        let label_c = Label::new("c");
        let mut inputs = vec![InputCoords::Coord(label_a.clone(), GridLoc::new(1, 5))];
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_a], GridLoc::new(1, 5));

        inputs.push(InputCoords::Offset(
            label_b.clone(),
            GridLoc::new(3, 15),
            label_a.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_b], GridLoc::new(4, 20));

        inputs.push(InputCoords::Between(
            label_c.clone(),
            label_a.clone(),
            label_b.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result[&label_c], GridLoc::new(2, 12));
    }

    #[test]
    fn test_input_sparse_map_pruning() {
        let label_a = Label::new("a");
        let label_b = Label::new("b");
        let label_c = Label::new("c");
        let label_d = Label::new("d");
        let mut inputs = vec![InputCoords::Offset(
            label_d.clone(),
            GridLoc::new(3, 15),
            label_a.clone(),
        )];
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 0);

        inputs.push(InputCoords::Between(
            label_c.clone(),
            label_a.clone(),
            label_b.clone(),
        ));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_input_sparse_map_reverse_logc() {
        let label_a = Label::new("a");
        let label_b = Label::new("b");
        let label_c = Label::new("c");
        let label_d = Label::new("d");
        let mut inputs = vec![
            InputCoords::Coord(label_a.clone(), GridLoc::new(1, 1)),
            InputCoords::Offset(label_d.clone(), GridLoc::new(3, 15), label_a.clone()),
        ];
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 2);

        inputs.push(InputCoords::Between(
            label_c.clone(),
            label_a.clone(),
            label_b.clone(),
        ));
        inputs.push(InputCoords::Coord(label_c.clone(), GridLoc::new(20, 20)));
        let result = input_to_sparse_map(&inputs);
        assert_eq!(result.len(), 4);
    }

    fn assert_x_is(lines: &[&str], expected: (i32, i32), note: &str) {
        let strings: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
        let clues = parse(&strings);
        let solved = solve_with_gaussian_elimination(&clues);
        let got = solved.get(&Label::new("X")).copied();
        assert_eq!(
            got,
            Some(GridLoc::new(expected.0, expected.1)),
            "Failed [{note}]. Full solved map: {solved:?}"
        );
    }

    #[test]
    fn gaussian_elimination_coupled_between_and_offset() {
        // X and B are both unknown; M is known.
        // M = (10, 20), M = (X + B) / 2 => X + B = (20, 40)
        // X - B = (4, 10)
        // Solving gives X = (12, 25), B = (8, 15).
        assert_x_is(
            &[
                "M is at 10,20",
                "M is between X and B",
                "X is +4,+10 from B",
            ],
            (12, 25),
            "two coupled unknowns via Between + Offset",
        );
    }

    #[test]
    fn gaussian_elimination_x_is_an_endpoint_of_between() {
        // M = (X + A) / 2 => X = 2*M - A
        // M = (50, 50), A = (40, 30) => X = (60, 70)
        assert_x_is(
            &["M is at 50,50", "A is at 40,30", "M is between X and A"],
            (60, 70),
            "X as first endpoint of Between",
        );
    }

    #[test]
    fn gaussian_elimination_x_is_second_endpoint_of_between() {
        assert_x_is(
            &["M is at 50,50", "A is at 40,30", "M is between A and X"],
            (60, 70),
            "X as second endpoint of Between",
        );
    }

    #[test]
    fn gaussian_elimination_reverse_offset_chain() {
        // A is known; B is offset from A; X is offset from B, but only reverse/chain links exist.
        // A = (100, 100)
        // B is +10,-5 from A => B = (110, 95)
        // B is -20,+15 from X => B - X = (-20, 15) => X = (130, 80)
        assert_x_is(
            &[
                "A is at 100,100",
                "B is +10,-5 from A",
                "B is -20,+15 from X",
            ],
            (130, 80),
            "offset where X is the base ('from X')",
        );
    }

    #[test]
    fn gaussian_elimination_free_variables_present_alongside_solvable_x() {
        // G and H have no anchor, while X has a valid chain.
        assert_x_is(
            &[
                "G is +1,+1 from H",
                "A is at 10,10",
                "B is +5,+5 from A",
                "X is between A and B",
            ],
            (13, 13),
            "unanchored G/H alongside solvable X",
        );
    }

    #[test]
    fn gaussian_elimination_free_variables_registered_before_x() {
        // G and H appear before X in input order.
        assert_x_is(
            &["G is +0,+0 from H", "X is at 7,9"],
            (7, 9),
            "free variables registered before X",
        );
    }

    #[test]
    fn gaussian_elimination_x_registered_before_free_variables_that_cancel() {
        // 2*M - X - G = 0
        // 2*M - A - H = 0
        // G - H = 0
        // A = (20, 30)
        // Subtracting gives X = A + (H - G) = (20, 30) even though G and H are free.
        assert_x_is(
            &[
                "M is between X and G",
                "M is between A and H",
                "G is +0,+0 from H",
                "A is at 20,30",
            ],
            (20, 30),
            "X before free variables that cancel out",
        );
    }

    #[test]
    fn gaussian_elimination_odd_midpoint_sum() {
        // A = (1, 2), B = (2, 3) => midpoint = (1.5, 2.5)
        // Check what happens with non-integer intermediate values in Between.
        assert_x_is(
            &["A is at 1,2", "B is at 2,3", "X is between A and B"],
            (2, 3),
            "non-integer midpoint coordinates",
        );
    }

    #[test]
    fn gaussian_elimination_duplicate_or_redundant_equations() {
        assert_x_is(
            &[
                "A is at 10,10",
                "B is +10,+10 from A",
                "B is at 20,20",
                "X is between A and B",
            ],
            (15, 15),
            "redundant/overdetermined equations",
        );
    }

    #[test]
    fn gaussian_elimination_x_appears_only_in_underdetermined_system() {
        // Intentionally underdetermined: X - Y = (5, 5) with no anchor.
        // Prints the solved map so you can see whether X is omitted (`None`).
        let lines = vec!["X is +5,+5 from Y".to_string()];
        let clues = parse(&lines);
        let solved = solve_with_gaussian_elimination(&clues);
        println!("Underdetermined map: {solved:?}");
        assert_eq!(solved.get(&Label::new("X")), None);
    }
}
