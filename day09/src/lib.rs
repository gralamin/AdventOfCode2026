extern crate filelib;

pub use filelib::load_no_blanks;

use gridlib::Direction;
use gridlib::Grid;
use gridlib::GridCoordinate;
use gridlib::GridPrintable;
use gridlib::GridTraversable;
use std::collections::VecDeque;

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

fn pipe_exits(tile: TileType) -> &'static [Direction] {
    match tile {
        TileType::Vertical => &[Direction::NORTH, Direction::SOUTH],
        TileType::Horizontal => &[Direction::EAST, Direction::WEST],
        TileType::DownRight => &[Direction::SOUTH, Direction::EAST],
        TileType::DownLeft => &[Direction::SOUTH, Direction::WEST],
        TileType::UpRight => &[Direction::NORTH, Direction::EAST],
        TileType::UpLeft => &[Direction::NORTH, Direction::WEST],
        TileType::Obstruction | TileType::Damaged => &[],
    }
}

fn opposite_dir(dir: Direction) -> Direction {
    match dir {
        Direction::NORTH => Direction::SOUTH,
        Direction::SOUTH => Direction::NORTH,
        Direction::EAST => Direction::WEST,
        Direction::WEST => Direction::EAST,
        _ => panic!("Unexpected direction: {:?}", dir),
    }
}

fn tile_opens_toward(tile: TileType, dir: Direction) -> bool {
    pipe_exits(tile).contains(&dir)
}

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
        //info!("{:?} -> {:?} -> {}", coord, v, time_needed);
        print_cost += time_needed;
    }

    return print_cost;
}

/// We must make a single connected circuit.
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
/// assert_eq!(day09::puzzle_b(&vec1), 2663193);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> TraceTime {
    let mut puzzle = parse(string_list);
    info!("Initial");
    print_map(&puzzle);

    // Use plain fill_map (no DSU cycle blocking)
    fill_map(&mut puzzle);
    info!("Filled");
    print_map(&puzzle);

    let target_pipe_count = puzzle
        .coord_iter()
        .filter(|&c| puzzle.get_value(c).unwrap() != TileType::Obstruction)
        .count();

    let damaged_coords: Vec<GridCoordinate> = puzzle
        .coord_iter()
        .filter(|&c| puzzle.get_value(c).unwrap() == TileType::Damaged)
        .collect();

    if !solve_no_dsu(&mut puzzle, &damaged_coords, 0, target_pipe_count) {
        panic!("Unable to find solution");
    }

    info!("More Filled Loop");
    print_map(&puzzle);

    let mut print_cost = 0;
    for coord in puzzle.coord_iter() {
        let v = puzzle.get_value(coord).unwrap();
        print_cost += get_time(coord, v);
    }
    return print_cost;
}

// We initially tried a DSU and that was too slow so here is the new solution
// We look at neighbors to try and smart trial and error, try whatever pieces are valid, and try to catch mini-loops where we can.
fn solve_no_dsu(
    grid: &mut PuzzleGrid,
    damaged_coords: &[GridCoordinate],
    index: usize,
    target_pipe_count: usize,
) -> bool {
    if index >= damaged_coords.len() {
        return is_single_continuous_loop(grid);
    }

    let pos = damaged_coords[index];
    if grid.get_value(pos).unwrap() != TileType::Damaged {
        return solve_no_dsu(grid, damaged_coords, index + 1, target_pipe_count);
    }

    let (candidates, check_loop_after) = get_possible_tiles(grid, pos);
    if candidates.is_empty() {
        return false;
    }

    for tile in candidates {
        grid.set_value(pos, tile);

        if check_loop_after {
            match check_loop_from(grid, pos, target_pipe_count) {
                LoopStatus::InvalidSubloop => {
                    grid.set_value(pos, TileType::Damaged);
                    continue;
                }
                LoopStatus::Solved => return true,
                LoopStatus::Open => {}
            }
        }

        if solve_no_dsu(grid, damaged_coords, index + 1, target_pipe_count) {
            return true;
        }

        grid.set_value(pos, TileType::Damaged);
    }

    return false;
}

enum LoopStatus {
    Open,
    InvalidSubloop,
    Solved,
}

fn check_loop_from(
    grid: &PuzzleGrid,
    start: GridCoordinate,
    target_pipe_count: usize,
) -> LoopStatus {
    let start_tile = grid.get_value(start).unwrap();
    let Some(&first_dir) = pipe_exits(start_tile).first() else {
        return LoopStatus::Open;
    };

    let mut curr = start;
    let mut dir = first_dir;
    let mut loop_len = 1;

    loop {
        let adj = grid.get_adjacent_coordinates_and_direction(curr);
        let Some((next_coord, _)) = adj.into_iter().find(|(_, d)| *d == dir) else {
            return LoopStatus::Open;
        };
        let next_tile = grid.get_value(next_coord).unwrap();
        if matches!(next_tile, TileType::Damaged | TileType::Obstruction) {
            return LoopStatus::Open;
        }
        let incoming = opposite_dir(dir);
        let exits = pipe_exits(next_tile);
        if !exits.contains(&incoming) {
            return LoopStatus::InvalidSubloop;
        }

        loop_len += 1;
        if next_coord == start {
            return if loop_len - 1 < target_pipe_count {
                LoopStatus::InvalidSubloop
            } else {
                LoopStatus::Solved
            };
        }

        dir = if exits[0] == incoming {
            exits[1]
        } else {
            exits[0]
        };
        curr = next_coord;
    }
}

fn get_possible_tiles(grid: &PuzzleGrid, pos: GridCoordinate) -> (Vec<TileType>, bool) {
    let adj = grid.get_adjacent_coordinates_and_direction(pos);
    let mut required = Vec::with_capacity(4);
    let mut possible = Vec::with_capacity(4);

    for dir in Direction::cardinal_iterator() {
        let Some((n_coord, _)) = adj.iter().find(|(_, d)| *d == *dir) else {
            continue;
        };
        let n_tile = grid.get_value(*n_coord).unwrap();
        match n_tile {
            TileType::Obstruction => {}
            TileType::Damaged => possible.push(dir),
            _ => {
                if tile_opens_toward(n_tile, opposite_dir(*dir)) {
                    required.push(dir);
                }
            }
        }
    }

    if required.len() > 2 {
        return (vec![], false);
    }
    if required.len() == 2 {
        return (vec![dirs_to_tile(*required[0], *required[1])], true);
    }
    if required.len() == 1 {
        let tiles = possible
            .into_iter()
            .map(|d| dirs_to_tile(*required[0], *d))
            .collect();
        return (tiles, false);
    }

    let mut tiles = Vec::new();
    for i in 0..possible.len() {
        for j in (i + 1)..possible.len() {
            tiles.push(dirs_to_tile(*possible[i], *possible[j]));
        }
    }
    (tiles, false)
}

fn dirs_to_tile(a: Direction, b: Direction) -> TileType {
    match (a, b) {
        (Direction::WEST, Direction::EAST) | (Direction::EAST, Direction::WEST) => {
            TileType::Horizontal
        }
        (Direction::NORTH, Direction::SOUTH) | (Direction::SOUTH, Direction::NORTH) => {
            TileType::Vertical
        }
        (Direction::EAST, Direction::SOUTH) | (Direction::SOUTH, Direction::EAST) => {
            TileType::DownRight
        }
        (Direction::EAST, Direction::NORTH) | (Direction::NORTH, Direction::EAST) => {
            TileType::UpRight
        }
        (Direction::WEST, Direction::SOUTH) | (Direction::SOUTH, Direction::WEST) => {
            TileType::DownLeft
        }
        (Direction::WEST, Direction::NORTH) | (Direction::NORTH, Direction::WEST) => {
            TileType::UpLeft
        }
        _ => panic!("Invalid direction pair: {:?}, {:?}", a, b),
    }
}

/// Checks that:
/// 1. No `Damaged` tiles remain.
/// 2. Every placed pipe has both exits connected to a neighbor that opens back.
/// 3. All placed pipes form a single connected loop (degree-2 everywhere, 1 component).
fn is_single_continuous_loop(grid: &PuzzleGrid) -> bool {
    let mut pipe_coords = Vec::new();
    let width = grid.get_width();
    let height = grid.get_height();

    for coord in grid.coord_iter() {
        let tile = grid.get_value(coord).unwrap();
        match tile {
            TileType::Damaged => return false,
            TileType::Obstruction => {}
            _ => pipe_coords.push(coord),
        }
    }

    if pipe_coords.is_empty() {
        return false;
    }

    // Build adjacency list and verify every pipe connects cleanly to 2 neighbors.
    let mut connected_neighbors: Vec<Vec<GridCoordinate>> = vec![Vec::new(); width * height];

    let coord_to_index = |c: GridCoordinate| -> usize { c.y * width + c.x };

    for &coord in &pipe_coords {
        let tile = grid.get_value(coord).unwrap();
        let exits = pipe_exits(tile);
        let adj = grid.get_adjacent_coordinates_and_direction(coord);

        let mut links = Vec::with_capacity(2);
        for &exit in exits {
            let Some((n_coord, _)) = adj.iter().find(|(_, dir)| *dir == exit) else {
                return false;
            };
            let n_tile = grid.get_value(*n_coord).unwrap();
            if !tile_opens_toward(n_tile, opposite_dir(exit)) {
                return false;
            }
            links.push(*n_coord);
        }

        if links.len() != 2 {
            return false;
        }
        connected_neighbors[coord_to_index(coord)] = links;
    }

    // BFS from the first pipe tile to verify all pipes belong to one loop.
    let mut visited = vec![false; width * height];
    let mut queue = VecDeque::new();

    let start = pipe_coords[0];
    visited[coord_to_index(start)] = true;
    queue.push_back(start);
    let mut visited_count = 0;

    while let Some(curr) = queue.pop_front() {
        visited_count += 1;
        for &next in &connected_neighbors[coord_to_index(curr)] {
            let next_index = coord_to_index(next);
            if !visited[next_index] {
                visited[next_index] = true;
                queue.push_back(next);
            }
        }
    }

    return visited_count == pipe_coords.len();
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

    #[test]
    fn test_puzzle_b() {
        let vec1: Vec<String> = vec!["F-7", "|#|", "L-J"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 50104;
        assert_eq!(puzzle_b(&vec1), expected);

        let vec1: Vec<String> = vec!["...#..", "......", "F...F.", "L..7..", "......", "...#.."]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = 662985;
        assert_eq!(puzzle_b(&vec1), expected);
    }
}
