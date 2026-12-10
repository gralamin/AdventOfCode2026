extern crate filelib;

pub use filelib::load_no_blanks;

use gridlib::Direction;
use gridlib::Grid;
use gridlib::GridCoordinate;
use gridlib::GridOverlay;
use gridlib::GridPrintable;
use gridlib::GridRotation;
use gridlib::GridTraversable;
use gridlib::SimpleGridOverlay;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type TraceTime = usize;

// Normal structure derives
//#[derive(Debug, Copy, Clone, PartialEq)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum TileType {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl TileType {
    fn from_char(c: char) -> Self {
        return match c {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => panic!("Cannot parse {}", c),
        };
    }

    fn to_base_time(self) -> TraceTime {
        return match self {
            Self::Obstruction => 0,
            Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        };
    }
}

impl GridPrintable for TileType {
    fn get_character(&self) -> char {
        return match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::DownRight => 'F',
            Self::DownLeft => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
        };
    }
}

type PuzzleGrid = Grid<TileType>;

fn get_position_factor(coord: GridCoordinate) -> TraceTime {
    return 1 + coord.y + coord.x * 1000;
}

fn get_time(coord: GridCoordinate, tile: TileType) -> TraceTime {
    return tile.to_base_time() * get_position_factor(coord);
}

fn parse(string_list: &Vec<String>) -> PuzzleGrid {
    let height = string_list.len();
    let width = string_list.first().unwrap().len();
    let mut values = vec![];
    for line in string_list {
        for character in line.chars() {
            let v = TileType::from_char(character);
            values.push(v);
        }
    }

    return PuzzleGrid::new(width, height, values);
}

fn print_map(grid: &PuzzleGrid) {
    info!("Grid map: \n{:?}", grid.grid_strings());
}

fn fill_map(grid: &mut PuzzleGrid) {
    loop {
        let mut count = 0;

        for coord in grid.coord_iter() {
            let tile = grid.get_value(coord).unwrap();
            if tile != TileType::Damaged {
                // Do not change
                continue;
            }
            // Get neighbors
            let neighbor_coords: Vec<(GridCoordinate, Direction)> =
                grid.get_adjacent_coordinates_and_direction(coord);
            let neighbors: Vec<(TileType, Direction)> = neighbor_coords
                .iter()
                .map(|(coord, direction)| (grid.get_value(*coord).unwrap(), *direction))
                .collect();

            //info!("Trying to fill {}", coord);
            if let Some(new_tile) = try_tile(&neighbors) {
                count += 1;
                grid.set_value(coord, new_tile);
            }
        }

        if count == 0 {
            break;
        }
    }
}

// Attempt to fill in a tile
fn try_tile(neighbors: &Vec<(TileType, Direction)>) -> Option<TileType> {
    let mut can_go_up = false;
    let mut can_go_left = false;
    let mut can_go_right = false;
    let mut can_go_down = false;
    let mut must_go_up = false;
    let mut must_go_left = false;
    let mut must_go_right = false;
    let mut must_go_down = false;
    let mut possible_dirs = 0;
    let mut required_dirs = 0;
    for (neighbor_tile, direction) in neighbors {
        if *direction == Direction::NORTH {
            must_go_up = *neighbor_tile == TileType::Vertical
                || *neighbor_tile == TileType::DownRight
                || *neighbor_tile == TileType::DownLeft;
            can_go_up = must_go_up || *neighbor_tile == TileType::Damaged;
            if must_go_up {
                //info!("Must go up");
                required_dirs += 1;
            }
            if can_go_up {
                possible_dirs += 1;
            }
        } else if *direction == Direction::EAST {
            must_go_right = *neighbor_tile == TileType::Horizontal
                || *neighbor_tile == TileType::DownLeft
                || *neighbor_tile == TileType::UpLeft;
            can_go_right = must_go_right || *neighbor_tile == TileType::Damaged;
            if must_go_right {
                //info!("Must go right");
                required_dirs += 1;
            }
            if can_go_right {
                possible_dirs += 1;
            }
        } else if *direction == Direction::WEST {
            must_go_left = *neighbor_tile == TileType::Horizontal
                || *neighbor_tile == TileType::DownRight
                || *neighbor_tile == TileType::UpRight;
            can_go_left = must_go_left || *neighbor_tile == TileType::Damaged;
            if must_go_left {
                //info!("Must go left");
                required_dirs += 1;
            }
            if can_go_left {
                possible_dirs += 1;
            }
        } else if *direction == Direction::SOUTH {
            must_go_down = *neighbor_tile == TileType::Vertical
                || *neighbor_tile == TileType::UpRight
                || *neighbor_tile == TileType::UpLeft;
            can_go_down = must_go_down || *neighbor_tile == TileType::Damaged;
            if must_go_down {
                //info!("Must go down");
                required_dirs += 1;
            }
            if can_go_down {
                possible_dirs += 1;
            }
        }
    }

    let mut candidates = vec![];

    if possible_dirs <= 1 {
        // nothing to do
    } else if possible_dirs == 2 {
        // Unique tile based on direction
        if can_go_up && can_go_left {
            candidates.push(TileType::UpLeft);
        }
        if can_go_up && can_go_right {
            candidates.push(TileType::UpRight);
        }
        if can_go_up && can_go_down {
            candidates.push(TileType::Vertical);
        }
        if can_go_down && can_go_left {
            candidates.push(TileType::DownLeft);
        }
        if can_go_down && can_go_right {
            candidates.push(TileType::DownRight);
        }
        if can_go_left && can_go_right {
            candidates.push(TileType::Horizontal);
        }
    } else if possible_dirs == 3 {
        if !can_go_up {
            candidates.push(TileType::DownLeft);
            candidates.push(TileType::DownRight);
            candidates.push(TileType::Horizontal);
        } else if !can_go_left {
            candidates.push(TileType::UpRight);
            candidates.push(TileType::DownRight);
            candidates.push(TileType::Vertical);
        } else if !can_go_right {
            candidates.push(TileType::UpLeft);
            candidates.push(TileType::DownLeft);
            candidates.push(TileType::Vertical);
        } else {
            candidates.push(TileType::UpLeft);
            candidates.push(TileType::UpRight);
            candidates.push(TileType::Horizontal);
        }
    } else if possible_dirs == 4 {
        // Everything a candidate
        candidates.push(TileType::Horizontal);
        candidates.push(TileType::Vertical);
        candidates.push(TileType::UpLeft);
        candidates.push(TileType::UpRight);
        candidates.push(TileType::DownLeft);
        candidates.push(TileType::DownRight);
    }

    let mut required_candidates = vec![];
    if required_dirs == 0 {
        // Everything a candidate
        required_candidates.push(TileType::Horizontal);
        required_candidates.push(TileType::Vertical);
        required_candidates.push(TileType::UpLeft);
        required_candidates.push(TileType::UpRight);
        required_candidates.push(TileType::DownLeft);
        required_candidates.push(TileType::DownRight);
    } else if required_dirs == 1 {
        // everything but that dir
        if must_go_up {
            required_candidates.push(TileType::UpLeft);
            required_candidates.push(TileType::UpRight);
            required_candidates.push(TileType::Vertical);
        } else if must_go_left {
            required_candidates.push(TileType::UpLeft);
            required_candidates.push(TileType::DownLeft);
            required_candidates.push(TileType::Horizontal);
        } else if must_go_right {
            required_candidates.push(TileType::UpRight);
            required_candidates.push(TileType::DownRight);
            required_candidates.push(TileType::Horizontal);
        } else {
            required_candidates.push(TileType::DownLeft);
            required_candidates.push(TileType::DownRight);
            required_candidates.push(TileType::Vertical);
        }
    } else if required_dirs == 2 {
        // one unique possiblity
        if must_go_up && must_go_left {
            required_candidates.push(TileType::UpLeft);
        }
        if must_go_up && must_go_right {
            required_candidates.push(TileType::UpRight);
        }
        if must_go_up && must_go_down {
            required_candidates.push(TileType::Vertical);
        }
        if must_go_down && must_go_left {
            required_candidates.push(TileType::DownLeft);
        }
        if must_go_down && must_go_right {
            required_candidates.push(TileType::DownRight);
        }
        if must_go_left && must_go_right {
            required_candidates.push(TileType::Horizontal);
        }
    } else if required_dirs >= 3 {
        // Impossible
        panic!("More than 3 directions required");
    }

    // Compare candidates
    let compared: Vec<TileType> = candidates
        .clone()
        .into_iter()
        .filter(|item| required_candidates.contains(item))
        .collect();
    if compared.len() == 0 {
        // No possible answer
        panic!(
            "Cannot find answer: {:?}, {:?}",
            candidates, required_candidates
        );
    } else if compared.len() > 1 {
        // Cannot derive a unique answer
        return None;
    } else {
        // Valid Answer!
        return Some(compared[0]);
    }
}

/// Figure out where the missing tiles are, then figure out micro seconds to print
/// ```
/// let vec1: Vec<String> = vec![
///     "..........",
///     ".|.F..|...",
///     "..|....-..",
///     "...L.F-..J",
///     "L...#...-.",
///     ".....-...|",
///     "..7#L..|..",
///     "|.........",
///     "..||..-.-.",
///     ".........."
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day09::puzzle_a(&vec1), 1853455);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> TraceTime {
    let mut puzzle = parse(string_list);
    info!("Initial");
    print_map(&puzzle);

    fill_map(&mut puzzle);
    info!("Filled");
    print_map(&puzzle);

    let mut print_cost = 0;
    for coord in puzzle.coord_iter() {
        let v = puzzle.get_value(coord).unwrap();
        let time_needed = get_time(coord, v);
        info!("{:?} -> {:?} -> {}", coord, v, time_needed);
        print_cost += time_needed;
    }

    return print_cost;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day09::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_puzzle_a() {
        let vec1: Vec<String> = vec!["F-7", "|#|", "L-J"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 50104;
        assert_eq!(puzzle_a(&vec1), expected);

        let vec1: Vec<String> = vec!["...#..", "......", "F...F.", "L..7..", "......", "...#.."]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 290521;
        assert_eq!(puzzle_a(&vec1), expected);
    }

    #[test]
    fn test_get_time() {
        assert_eq!(get_time(GridCoordinate::new(0, 0), TileType::Vertical), 2);
        assert_eq!(
            get_time(GridCoordinate::new(2, 25), TileType::UpLeft),
            26338
        );
    }
}
