extern crate filelib;

pub use filelib::load;

use gridlib::{Direction, Grid, GridCoordinate, GridTraversable};
use gridlib::{GridOverlay, GridPrintable};

use std::collections::{HashMap, HashSet, VecDeque};

type PathType = Vec<Direction>;
// child coordinate -> (parent coordinate, direction moved to reach child)
type PathBuilderType = HashMap<GridCoordinate, (GridCoordinate, Direction)>;
type QueueType = VecDeque<GridCoordinate>;
type VisitType = HashSet<GridCoordinate>;

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum TileType {
    PATH,
    CRYSTAL,
    SHELTER,
}

impl TileType {
    fn from_char(c: char) -> Self {
        return match c {
            '.' => Self::PATH,
            '#' => Self::CRYSTAL,
            'S' => Self::SHELTER,
            _ => panic!("Cannot parse: {}", c),
        };
    }
}

impl GridPrintable for TileType {
    fn get_character(&self) -> char {
        return match self {
            Self::PATH => '.',
            Self::CRYSTAL => '#',
            Self::SHELTER => 'S',
        };
    }
}

type Region = Grid<TileType>;
const UNREACHABLE: i64 = i64::MAX / 4;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Robot {
    location: GridCoordinate,
}

impl Robot {
    fn new(c: GridCoordinate) -> Self {
        return Self { location: c };
    }
}

impl GridPrintable for Robot {
    fn get_character(&self) -> char {
        return '@';
    }
}

impl GridOverlay for Robot {
    fn get_position(&self) -> GridCoordinate {
        return self.location;
    }
}

fn parse_region(string_list: &Vec<String>) -> (Region, Vec<Robot>) {
    info!("Parsing {:?}", string_list);
    let height = string_list.len();
    let width = string_list.first().unwrap().len();
    info!("h x w: {}, {}", height, width);

    let mut values = vec![];
    let mut robots = vec![];
    for (y, line) in string_list.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '@' {
                // robot
                let location = GridCoordinate::new(x, y);
                robots.push(Robot::new(location));
                // Fill the tile with a path
                values.push(TileType::PATH);
            } else {
                values.push(TileType::from_char(c));
            }
        }
    }

    return (Region::new(width, height, values), robots);
}

fn parse_regions_and_robots(string_list: &Vec<String>) -> Vec<(Region, Vec<Robot>)> {
    let mut results = vec![];
    let mut cur_region_line: Vec<String> = vec![];
    for line in string_list {
        if line != "" {
            cur_region_line.push(line.to_string());
            continue;
        }
        let (region, robot) = parse_region(&cur_region_line);
        results.push((region, robot));
        cur_region_line = vec![];
    }
    let (region, robot) = parse_region(&cur_region_line);
    results.push((region, robot));

    return results;
}

/// Get robots to shelters
/// ```
/// let vec1: Vec<String> = vec![
///     "###################",
///     "#@#...#@....#@....#",
///     "#.#.#.#.###.#.#####",
///     "#...#.#.#.#.#.#...#",
///     "#.#####.#.#.#.#.#.#",
///     "#....S#...#S#...#S#",
///     "###################",
/// "",
/// "#########################",
/// "#@..#.#@....#@..#.#@....#",
/// "#.###.#.#####.#.#.#####.#",
/// "#.....#.#...#.#.#.#.#...#",
/// "#####.#.#.###.###.#.#.###",
/// "#....S#....S#....S#....S#",
/// "#########################",
/// "",
/// "#########################",
/// "#@..#...#@....#.#@......#",
/// "#.#.#.#.#.#####.#.#.#####",
/// "#.#...#.#.#.....#.#.....#",
/// "#.#######.#.###.#.#####.#",
/// "#...#...#.#...#.#.#...#.#",
/// "#.#.#.###.###.#.#.###.#.#",
/// "#.#....S#.....#S#...#..S#",
/// "#########################"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day10::puzzle_a(&vec1), 48384);
/// ```
pub fn puzzle_a(string_list: &Vec<String>) -> usize {
    let regions_and_bots = parse_regions_and_robots(string_list);
    let instruction_amounts: Vec<usize> = regions_and_bots
        .iter()
        .map(|(region, robots)| bfs_to_shelter(region, robots).into_iter().sum())
        .collect();
    return instruction_amounts.iter().product();
}

fn get_shelter_locations(region: &Region) -> Vec<GridCoordinate> {
    let mut result = vec![];
    for c in region.coord_iter() {
        if region.get_value(c).unwrap() == TileType::SHELTER {
            result.push(c);
        }
    }
    return result;
}

fn print_map(region: &Region, robots: &Vec<Robot>) {
    info!(
        "{}",
        region.grid_strings_with_overlay(robots.clone()).join("\n")
    );
    info!("");
}

// number of instructions per robot
fn bfs_to_shelter(region: &Region, robots: &Vec<Robot>) -> Vec<usize> {
    // Debug check map is right
    print_map(region, robots);

    // each robot can only get to one shelter
    // So find path to each shelter reachable and number of instructions, then choose the lowest total among them
    // Start off with any shelter that cannot be reached by others.
    let mut results: Vec<usize> = vec![];
    // Assuming same number of robots as shelters, if something break check this!
    let max_size = robots.len();
    let shelters = get_shelter_locations(region);
    let mut dist: Vec<Vec<Option<usize>>> = vec![vec![None; max_size]; max_size];
    let mut total_real: usize = 0;
    for (robot_index, cur_robot) in robots.iter().enumerate() {
        for (shelter_index, cur_shelter) in shelters.iter().enumerate() {
            if let Some(directions) = bfs(region, cur_robot.location, *cur_shelter) {
                info!(
                    "Robot at {:?} can get to shelter at {:?} via {:?}",
                    cur_robot, cur_shelter, directions
                );
                let len = directions.len();
                dist[robot_index][shelter_index] = Some(len);
                total_real += len;
            }
        }
    }
    // Square cost matrix, unreachable pairs get a penalty larger than any real total
    let big = total_real + 1;
    let mut cost = vec![vec![big; max_size]; max_size];
    for robot_index in 0..max_size {
        for shelter_index in 0..max_size {
            if let Some(d) = dist[robot_index][shelter_index] {
                cost[robot_index][shelter_index] = d;
            }
        }
    }

    let assignment = hungarian(&cost);

    // Convert to results: (shelter index) per robot
    for robot_index in 0..max_size {
        let shelter_index = assignment[robot_index];
        if shelter_index < max_size {
            if let Some(len) = dist[robot_index][shelter_index] {
                results.push(len);
            }
        }
    }

    info!("Results for this region: {:?}", results);
    return results;
}

fn bfs(
    region: &Region,
    robot: GridCoordinate,
    shelter_location: GridCoordinate,
) -> Option<PathType> {
    let mut visited = VisitType::new();
    let mut queue = QueueType::new();
    let mut parent = PathBuilderType::new();

    visited.insert(robot);
    queue.push_back(robot);

    while let Some(coord) = queue.pop_front() {
        if coord == shelter_location {
            return Some(build_path(robot, shelter_location, &parent));
        }

        for (next, dir) in region.get_adjacent_coordinates_and_direction(coord) {
            if region.get_value(next).unwrap() == TileType::CRYSTAL {
                continue;
            }

            if visited.insert(next) {
                parent.insert(next, (coord, dir));
                queue.push_back(next);
            }
        }
    }
    return None;
}

fn build_path(start: GridCoordinate, end: GridCoordinate, parent: &PathBuilderType) -> PathType {
    let mut path = vec![];
    let mut curr = end;
    while curr != start {
        let &(prev, dir) = parent.get(&curr).expect("broken parent chain");
        path.push(dir);
        curr = prev;
    }
    path.reverse();
    return path;
}

/// Hungarian algorithm (O(n^3)) for a square cost matrix.
/// Returns, for each row, the column it is assigned to.
/// https://en.wikipedia.org/wiki/Hungarian_algorithm
fn hungarian(cost: &Vec<Vec<usize>>) -> Vec<usize> {
    let cost_len = cost.len();

    // Rows and columns are 1-indexed internally; index 0 is a sentinel.
    // The potentials are offsets that keep every reduced cost >= 0.
    // This is done simply to make implementation nicer.
    let mut row_potential = vec![0i64; cost_len + 1];
    let mut col_potential = vec![0i64; cost_len + 1];

    let mut row_matched_to_col = vec![0usize; cost_len + 1];

    // alt_path[c] = previous column on the alternating path that reached column c
    let mut alt_path = vec![0usize; cost_len + 1];

    for new_row in 1..=cost_len {
        row_matched_to_col[0] = new_row;
        let mut current_col = 0;

        let mut smallest_reduced_cost = vec![UNREACHABLE; cost_len + 1];
        let mut col_visited = vec![false; cost_len + 1];

        // Grow an alternating path until we reach an unmatched column
        loop {
            col_visited[current_col] = true;
            let current_row = row_matched_to_col[current_col];
            let mut delta = UNREACHABLE;
            let mut next_col = 0;

            for col in 1..=cost_len {
                if !col_visited[col] {
                    let reduced_cost = cost[current_row - 1][col - 1] as i64
                        - row_potential[current_row]
                        - col_potential[col];
                    if reduced_cost < smallest_reduced_cost[col] {
                        smallest_reduced_cost[col] = reduced_cost;
                        alt_path[col] = current_col;
                    }
                    if smallest_reduced_cost[col] < delta {
                        delta = smallest_reduced_cost[col];
                        next_col = col;
                    }
                }
            }

            // Adjust potentials so at least one new zero-reduced-cost edge appears
            for col in 0..=cost_len {
                if col_visited[col] {
                    row_potential[row_matched_to_col[col]] += delta;
                    col_potential[col] -= delta;
                } else {
                    smallest_reduced_cost[col] -= delta;
                }
            }

            current_col = next_col;
            if row_matched_to_col[current_col] == 0 {
                break; // found an unmatched column
            }
        }

        // Walk back along the path, flipping matches to include the new row
        loop {
            let prev = alt_path[current_col];
            row_matched_to_col[current_col] = row_matched_to_col[prev];
            current_col = prev;
            if current_col == 0 {
                break;
            }
        }
    }

    // Invert row_matched_to_col into a row -> column assignment (back to 0-indexed)
    let mut assignment = vec![0usize; cost_len];
    for col in 1..=cost_len {
        assignment[row_matched_to_col[col] - 1] = col - 1;
    }
    return assignment;
}

/// Foo
/// ```
/// let vec1: Vec<String> = vec![
///     "foo"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day10::puzzle_b(&vec1), 0);
/// ```
pub fn puzzle_b(string_list: &Vec<String>) -> u32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hungarian_empty_matrix() {
        let cost: Vec<Vec<usize>> = vec![];
        assert_eq!(hungarian(&cost), Vec::<usize>::new());
    }

    #[test]
    fn test_hungarian_single_element() {
        let cost = vec![vec![7]];
        assert_eq!(hungarian(&cost), vec![0]);
    }

    #[test]
    fn test_hungarian_is_cheapest() {
        let cost = vec![vec![1, 9, 9], vec![9, 1, 9], vec![9, 9, 1]];
        let assignment = hungarian(&cost);
        assert_eq!(assignment, vec![0, 1, 2]);
    }

    #[test]
    fn test_hungarian_anti_diagonal_is_cheapest() {
        let cost = vec![vec![9, 9, 1], vec![9, 1, 9], vec![1, 9, 9]];
        let assignment = hungarian(&cost);
        assert_eq!(assignment, vec![2, 1, 0]);
    }
}
