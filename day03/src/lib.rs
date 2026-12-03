extern crate filelib;

pub use filelib::load_no_blanks;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]

fn check_square(x: usize, y: usize, cur_v: usize, input: &Vec<String>) -> bool {
    return has_tree(x + cur_v, y, input)
        && has_tree(x, y + cur_v, input)
        && has_tree(x + cur_v, y + cur_v, input);
}

fn has_tree(x: usize, y: usize, input: &Vec<String>) -> bool {
    if y >= input.len() {
        return false;
    }

    let x_check = &input[y];
    if x >= x_check.len() {
        return false;
    }

    return x_check.chars().nth(x).unwrap() == '#';
}

/// Find squares on grid, defined by # chars
/// ```
/// let vec1: Vec<String> = vec![
///     ".##..",".##.#",".....","#.##.","..##."
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day03::puzzle_a(&vec1), 2);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> u32 {
    // Iterate through the puzzle checking locations up to the width or height
    // Only look to the right or down, this prevents double counting
    let static_input = string_list.clone();
    // input is assumed to be a square
    let max_dimension = static_input.len();
    info!("Max dimension: {}", max_dimension);
    let mut count = 0;
    for (y, row) in string_list.iter().enumerate() {
        info!("Checking y: {}", y);
        for (x, c) in row.chars().enumerate() {
            info!("Checking x: {}", x);
            if c != '#' {
                continue;
            }
            let mut cur_v = 1;
            loop {
                if x + cur_v >= max_dimension || y + cur_v >= max_dimension {
                    break;
                }
                if check_square(x, y, cur_v, &static_input) {
                    count += 1;
                    info!("Square found at ({},{}) size {}", x, y, cur_v);
                }
                cur_v += 1;
            }
        }
    }
    return count;
}

/// Check square rotations as well
/// ```
/// let vec1: Vec<String> = vec![
///     "#.###",".##.#","##.##",".#.#.",".##.#"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day03::puzzle_b(&vec1), 5);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    // Iterate through the puzzle checking locations up to the width or height
    // Only look to the right or down, this prevents double counting
    let static_input = string_list.clone();
    // input is assumed to be a square
    let max_dimension = static_input.len();
    let max_dimension_signed: i64 = max_dimension.try_into().unwrap();
    info!("Max dimension: {}", max_dimension);
    let mut count = 0;
    for (y, row) in string_list.iter().enumerate() {
        info!("Checking y: {}", y);
        for (x, c) in row.chars().enumerate() {
            info!("Checking x: {}", x);
            if c != '#' {
                continue;
            }
            // Checking rotations will check normal squares as well
            // We need to find some deltas by trying rotations, this is matrix multiplication with
            // edge vectors
            let x_signed: i64 = x.try_into().unwrap();
            let y_signed: i64 = y.try_into().unwrap();

            for delta_y in -max_dimension_signed..max_dimension_signed {
                for delta_x in -max_dimension_signed..max_dimension_signed {
                    if delta_x == 0 && delta_y == 0 {
                        continue;
                    }

                    // Prevent double counting, abandon if we wind too far
                    if delta_y <= 0 && (delta_y != 0 || delta_x <= 0) {
                        continue;
                    }

                    // These you can find via matrix multiplicaiton
                    let x2_s = x_signed + delta_x;
                    if x2_s < 0 {
                        continue;
                    }
                    let x2: usize = x2_s.try_into().unwrap();

                    let x3_s = x_signed + delta_x - delta_y;
                    if x3_s < 0 {
                        continue;
                    }
                    let x3: usize = x3_s.try_into().unwrap();

                    let x4_s = x_signed - delta_y;
                    if x4_s < 0 {
                        continue;
                    }
                    let x4: usize = x4_s.try_into().unwrap();

                    let y2_s = y_signed + delta_y;
                    if y2_s < 0 {
                        continue;
                    }
                    let y2: usize = y2_s.try_into().unwrap();

                    let y3_s = y_signed + delta_y + delta_x;
                    if y3_s < 0 {
                        continue;
                    }
                    let y3: usize = y3_s.try_into().unwrap();

                    let y4_s = y_signed + delta_x;
                    if y4_s < 0 {
                        continue;
                    }
                    let y4: usize = y4_s.try_into().unwrap();

                    if has_tree(x2, y2, &static_input)
                        && has_tree(x3, y3, &static_input)
                        && has_tree(x4, y4, &static_input)
                    {
                        // Second rule, we must be the top left spot
                        if y > y2 || y > y3 || y > y4 {
                            continue;
                        }
                        // ys match, check xs if we equal
                        if (y == y2 && x > x2) || (y == y3 && x > x3) || (y == y4 && x > x4) {
                            continue;
                        }
                        count += 1;
                    }
                }
            }
        }
    }

    return count;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["#####", "#####", "#####", "#####", "#####"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 30;
        assert_eq!(puzzle_a(&vec1), expected);
    }

    #[test]
    fn test_puzzle_b() {
        let vec1: Vec<String> = vec!["#...#", ".....", ".....", ".....", "#...#"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(puzzle_b(&vec1), 1);

        let vec1: Vec<String> = vec![".#...", "....#", ".....", "#....", "...#."]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(puzzle_b(&vec1), 1);

        let vec1: Vec<String> = vec!["..#..", ".....", "#...#", ".....", "..#.."]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(puzzle_b(&vec1), 1);

        let vec1: Vec<String> = vec![
            "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(puzzle_b(&vec1), 1);

        let vec1: Vec<String> = vec![
            "#######", "#######", "#######", "#######", "#######", "#######", "#######",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(puzzle_b(&vec1), 196);
    }
}
