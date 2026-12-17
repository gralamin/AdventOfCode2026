extern crate filelib;

pub use filelib::load;

use gridlib::{Direction, Grid, GridCoordinate, GridPrintable, GridTraversable};

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

#[cfg(not(test))]
use log::info;

#[cfg(test)]
use std::println as info;

type Distance = u64;
type Offset = u64;
type RoomId = char;
type RoomIndex = usize;
type RecursiveGrid = Grid<RoomIndex>;
type MundaneGrid = Grid<TileType>;
type OpeningGraph = HashMap<SubNode, Vec<(SubNode, Distance)>>;
type Summary = HashMap<(Opening, Opening), Distance>;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum TileType {
    Wall,
    Empty,
}

impl TileType {
    fn from_char(c: char) -> Self {
        return match c {
            '#' => Self::Wall,
            '.' => Self::Empty,
            _ => panic!("Cannot parse tile: {}", c),
        };
    }
}

impl GridPrintable for TileType {
    fn get_character(&self) -> char {
        return match self {
            Self::Wall => '#',
            Self::Empty => '.',
        };
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Opening {
    direction: Direction,
    offset: Offset,
}

impl Opening {
    fn new(direction: Direction, offset: Offset) -> Self {
        return Self { direction, offset };
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct SubNode {
    coord: GridCoordinate,
    direction: Direction,
    offset: Offset,
}

impl SubNode {
    fn new(coord: GridCoordinate, direction: Direction, offset: Offset) -> Self {
        return Self {
            coord,
            direction,
            offset,
        };
    }
}

struct SearchNode {
    distance: Distance,
    node: SubNode,
}

// BinaryHeap is a max-heap, so reverse the comparison to pop the smallest distance first.
impl Ord for SearchNode {
    fn cmp(&self, other: &Self) -> Ordering {
        return other.distance.cmp(&self.distance);
    }
}

impl PartialOrd for SearchNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(other));
    }
}

impl PartialEq for SearchNode {
    fn eq(&self, other: &Self) -> bool {
        return self.distance == other.distance;
    }
}

impl Eq for SearchNode {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    id: RoomId,
    recursive: RecursiveGrid,
    mundane: MundaneGrid,
}

impl Room {
    /// Finds shortest paths between the four outer-wall openings of this room in mundane mode.
    fn connects(&self) -> Vec<((Opening, Opening), Distance)> {
        let height = self.mundane.get_height();
        let width = self.mundane.get_width();
        let openings = [
            (Direction::NORTH, GridCoordinate::new(width / 2, 0)),
            (Direction::WEST, GridCoordinate::new(0, height / 2)),
            (Direction::SOUTH, GridCoordinate::new(width / 2, height - 1)),
            (Direction::EAST, GridCoordinate::new(width - 1, height / 2)),
        ];

        let mut coord_to_direction: HashMap<GridCoordinate, Direction> = HashMap::new();
        for &(direction, coord) in &openings {
            coord_to_direction.insert(coord, direction);
        }

        let mut connections = vec![];
        for &(start_direction, start_coord) in &openings {
            let mut queue: VecDeque<(GridCoordinate, Distance)> = VecDeque::new();
            let mut visited: HashSet<GridCoordinate> = HashSet::new();
            queue.push_back((start_coord, 0));
            visited.insert(start_coord);

            while let Some((coord, distance)) = queue.pop_front() {
                for (next_coord, _) in self.mundane.get_adjacent_coordinates_and_direction(coord) {
                    if self.mundane.get_value(next_coord).unwrap() == TileType::Wall {
                        continue;
                    }
                    if !visited.insert(next_coord) {
                        continue;
                    }

                    let next_distance = distance + 1;
                    if let Some(&target_direction) = coord_to_direction.get(&next_coord) {
                        connections.push((
                            (
                                Opening::new(start_direction, 0),
                                Opening::new(target_direction, 0),
                            ),
                            next_distance,
                        ));
                        continue;
                    }
                    queue.push_back((next_coord, next_distance));
                }
            }
        }
        return connections;
    }
}

/// Maps a child room's edge opening onto the parent room's outer boundary, if it lies on one.
fn to_outer(node: SubNode, grid_size: usize, child_size: Offset) -> Option<Opening> {
    return match node.direction {
        Direction::WEST if node.coord.x == 0 => Some(Opening::new(
            Direction::WEST,
            node.coord.y as Offset * child_size + node.offset,
        )),
        Direction::EAST if node.coord.x == grid_size - 1 => Some(Opening::new(
            Direction::EAST,
            node.coord.y as Offset * child_size + node.offset,
        )),
        Direction::NORTH if node.coord.y == 0 => Some(Opening::new(
            Direction::NORTH,
            node.coord.x as Offset * child_size + node.offset,
        )),
        Direction::SOUTH if node.coord.y == grid_size - 1 => Some(Opening::new(
            Direction::SOUTH,
            node.coord.x as Offset * child_size + node.offset,
        )),
        _ => None,
    };
}

/// Builds the graph of openings across all child rooms at `level`, linking internal paths
/// with unit-cost steps across shared East/West and North/South room borders.
fn build_level_graph(
    grid: &RecursiveGrid,
    level: u32,
    rooms: &[Room],
    memo: &mut HashMap<(RoomIndex, u32), Summary>,
) -> OpeningGraph {
    let mut graph: OpeningGraph = HashMap::new();

    for coord in grid.coord_iter() {
        let child_room_idx = grid.get_value(coord).unwrap();
        let child_summary = summarize(child_room_idx, level - 1, rooms, memo);
        for (&(start_opening, end_opening), &distance) in &child_summary {
            let source = SubNode::new(coord, start_opening.direction, start_opening.offset);
            let target = SubNode::new(coord, end_opening.direction, end_opening.offset);
            graph.entry(source).or_default().push((target, distance));
        }
    }

    let nodes: Vec<SubNode> = graph.keys().copied().collect();
    for node in nodes {
        if node.direction == Direction::EAST {
            if let Some(east_coord) = grid.get_coordinate_by_direction(node.coord, Direction::EAST)
            {
                let west_neighbor = SubNode::new(east_coord, Direction::WEST, node.offset);
                if graph.contains_key(&west_neighbor) {
                    graph.entry(node).or_default().push((west_neighbor, 1));
                    graph.entry(west_neighbor).or_default().push((node, 1));
                }
            }
        }
        if node.direction == Direction::SOUTH {
            if let Some(south_coord) =
                grid.get_coordinate_by_direction(node.coord, Direction::SOUTH)
            {
                let north_neighbor = SubNode::new(south_coord, Direction::NORTH, node.offset);
                if graph.contains_key(&north_neighbor) {
                    graph.entry(node).or_default().push((north_neighbor, 1));
                    graph.entry(north_neighbor).or_default().push((node, 1));
                }
            }
        }
    }

    return graph;
}

/// Runs Dijkstra from `start` over the sub-room opening graph.
fn shortest_paths_from(graph: &OpeningGraph, start: SubNode) -> HashMap<SubNode, Distance> {
    let mut distances: HashMap<SubNode, Distance> = HashMap::new();
    let mut open_set = BinaryHeap::new();
    distances.insert(start, 0);
    open_set.push(SearchNode {
        distance: 0,
        node: start,
    });

    while let Some(SearchNode { distance, node }) = open_set.pop() {
        if distance > *distances.get(&node).unwrap_or(&Distance::MAX) {
            continue;
        }
        if let Some(edges) = graph.get(&node) {
            for &(neighbor, weight) in edges {
                let next_distance = distance + weight;
                if next_distance < *distances.get(&neighbor).unwrap_or(&Distance::MAX) {
                    distances.insert(neighbor, next_distance);
                    open_set.push(SearchNode {
                        distance: next_distance,
                        node: neighbor,
                    });
                }
            }
        }
    }

    return distances;
}

/// Computes the all-pairs shortest distances between outer-boundary openings of a room at `level`.
fn summarize(
    room_idx: RoomIndex,
    level: u32,
    rooms: &[Room],
    memo: &mut HashMap<(RoomIndex, u32), Summary>,
) -> Summary {
    if let Some(existing) = memo.get(&(room_idx, level)) {
        return existing.clone();
    }

    let summary = if level == 0 {
        rooms[room_idx].connects().into_iter().collect()
    } else {
        let grid = &rooms[room_idx].recursive;
        let grid_size = grid.get_width();
        let child_size = (grid_size as Offset).pow(level - 1);
        let graph = build_level_graph(grid, level, rooms, memo);

        let mut outer_summary = HashMap::new();
        for &source in graph.keys() {
            let Some(source_outer) = to_outer(source, grid_size, child_size) else {
                continue;
            };

            let distances = shortest_paths_from(&graph, source);
            for (&target, &distance) in &distances {
                if target != source {
                    if let Some(target_outer) = to_outer(target, grid_size, child_size) {
                        outer_summary.insert((source_outer, target_outer), distance);
                    }
                }
            }
        }
        outer_summary
    };

    memo.insert((room_idx, level), summary.clone());
    return summary;
}

fn parse_recursive_grid(
    lines: &Vec<String>,
    index_of: &HashMap<RoomId, RoomIndex>,
) -> RecursiveGrid {
    let height = lines.len();
    let width = lines.first().unwrap().len();
    let mut values = vec![];
    for row in lines {
        for ch in row.chars() {
            let room_index = *index_of
                .get(&ch)
                .unwrap_or_else(|| panic!("Unknown room letter '{}'", ch));
            values.push(room_index);
        }
    }
    return RecursiveGrid::new(width, height, values);
}

fn parse_mundane_grid(lines: &Vec<String>) -> MundaneGrid {
    let height = lines.len();
    let width = lines.first().unwrap().len();
    let mut values = vec![];
    for row in lines {
        for ch in row.chars() {
            values.push(TileType::from_char(ch));
        }
    }
    return MundaneGrid::new(width, height, values);
}

fn parse_rooms(string_list: &Vec<String>) -> Vec<Room> {
    let mut raw: Vec<(RoomId, Vec<Vec<String>>)> = vec![];
    for line in string_list {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Room \"") {
            let name = rest.chars().next().expect("Room name missing");
            raw.push((name, vec![vec![]]));
        } else if let Some((_, groups)) = raw.last_mut() {
            if trimmed.is_empty() {
                if !groups.last().unwrap().is_empty() {
                    groups.push(vec![]);
                }
            } else {
                groups.last_mut().unwrap().push(trimmed.to_string());
            }
        }
    }

    for (_, groups) in raw.iter_mut() {
        groups.retain(|group| !group.is_empty());
        assert_eq!(groups.len(), 2, "Each room needs a letter grid and a mask");
    }
    assert!(!raw.is_empty(), "No rooms found");

    let index_of: HashMap<RoomId, RoomIndex> = raw
        .iter()
        .enumerate()
        .map(|(index, (room_id, _))| (*room_id, index))
        .collect();

    let mut rooms = Vec::with_capacity(raw.len());
    for (id, groups) in raw {
        let recursive = parse_recursive_grid(&groups[0], &index_of);
        let mundane = parse_mundane_grid(&groups[1]);
        rooms.push(Room {
            id,
            recursive,
            mundane,
        });
    }

    info!("Parsed {} rooms", rooms.len());
    return rooms;
}

/// Fake Expand the rooms recursively (first grid under rooms) 8 times to get a giant map,
/// And then expand to mundane mode (the second group under rooms).
/// find the shortest path from any left square to any right edge empty space.
/// (. are empty spaces)
/// ```
/// let vec1: Vec<String> = vec![
///   "Room \"T\":",
///   "",
///   "92tt9",
///   "2929t",
///   "TTt2T",
///   "ttt29",
///   "99t9t",
///   "",
///   "##.##",
///   "##..#",
///   "..#..",
///   "#...#",
///   "##.##",
///   "",
///   "",
///   "Room \"t\":",
///   "",
///   "t9tt9",
///   "9t2tt",
///   "t9t9t",
///   "tt22t",
///   "9tt29",
///   "",
///   "##.##",
///   "##..#",
///   "..#..",
///   "#..##",
///   "##.##",
///   "",
///   "",
///   "Room \"9\":",
///   "",
///   "92229",
///   "ttt9t",
///   "t2ttt",
///   "t9t29",
///   "9tt9t",
///   "",
///   "##.##",
///   "###.#",
///   "..#..",
///   "#.###",
///   "##.##",
///   "",
///   "",
///   "Room \"2\":",
///   "",
///   "92299",
///   "222t2",
///   "222t2",
///   "9t222",
///   "29229",
///   "",
///   "##.##",
///   "#..##",
///   "..#..",
///   "##..#",
///   "##.##"
/// ].iter().map(|s| s.to_string()).collect();
/// assert_eq!(day12::puzzle_a(&vec1, 8), 19472200);
/// ```
///
/// Returns 0 if no path exists.
pub fn puzzle_a(string_list: &Vec<String>, recursive_expansions: usize) -> Distance {
    let rooms = parse_rooms(string_list);
    let root_idx = rooms.iter().position(|room| room.id == 'T').unwrap_or(0);
    let mut memo = HashMap::new();
    let summary = summarize(
        root_idx,
        (recursive_expansions + 1) as u32,
        &rooms,
        &mut memo,
    );

    return match summary
        .iter()
        .filter(|&(&(start, end), _)| {
            start.direction == Direction::WEST && end.direction == Direction::EAST
        })
        .map(|(_, &distance)| distance)
        .min()
    {
        Some(distance) => {
            info!("Shortest West-to-East distance: {}", distance);
            distance
        }
        None => {
            info!("No path found");
            0
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    fn input() -> Vec<String> {
        return INPUT.lines().map(|s| s.to_string()).collect();
    }

    fn expand_mundane_grid(rooms: &[Room], expansions: usize) -> MundaneGrid {
        let root_idx = rooms.iter().position(|room| room.id == 'T').unwrap_or(0);
        let mut current = RecursiveGrid::new(1, 1, vec![root_idx]);

        for _ in 0..=expansions {
            let current_size = current.get_width();
            let sub_size = rooms[root_idx].recursive.get_width();
            let next_size = current_size * sub_size;
            let mut next_values = vec![0usize; next_size * next_size];

            for parent_coord in current.coord_iter() {
                let child_grid = &rooms[current.get_value(parent_coord).unwrap()].recursive;
                for sub_coord in child_grid.coord_iter() {
                    let x = parent_coord.x * sub_size + sub_coord.x;
                    let y = parent_coord.y * sub_size + sub_coord.y;
                    next_values[x + y * next_size] = child_grid.get_value(sub_coord).unwrap();
                }
            }
            current = RecursiveGrid::new(next_size, next_size, next_values);
        }

        let current_size = current.get_width();
        let sub_size = rooms[root_idx].mundane.get_width();
        let out_size = current_size * sub_size;
        let mut out_values = vec![TileType::Wall; out_size * out_size];

        for parent_coord in current.coord_iter() {
            let mundane_grid = &rooms[current.get_value(parent_coord).unwrap()].mundane;
            for sub_coord in mundane_grid.coord_iter() {
                let x = parent_coord.x * sub_size + sub_coord.x;
                let y = parent_coord.y * sub_size + sub_coord.y;
                out_values[x + y * out_size] = mundane_grid.get_value(sub_coord).unwrap();
            }
        }
        return MundaneGrid::new(out_size, out_size, out_values);
    }

    fn brute_force(rooms: &[Room], expansions: usize) -> Option<Distance> {
        let grid = expand_mundane_grid(rooms, expansions);
        let height = grid.get_height();
        let width = grid.get_width();
        let mut visited: HashSet<GridCoordinate> = HashSet::new();
        let mut queue: VecDeque<(GridCoordinate, Distance)> = VecDeque::new();

        for y in 0..height {
            let start = GridCoordinate::new(0, y);
            if grid.get_value(start).unwrap() == TileType::Empty {
                visited.insert(start);
                queue.push_back((start, 0));
            }
        }

        while let Some((coord, distance)) = queue.pop_front() {
            if coord.x == width - 1 {
                return Some(distance);
            }
            for next in grid.get_adjacent_coordinates(coord) {
                if grid.get_value(next).unwrap() == TileType::Empty && visited.insert(next) {
                    queue.push_back((next, distance + 1));
                }
            }
        }
        return None;
    }

    #[test]
    fn mundane_mode_matches_example() {
        let rooms = parse_rooms(&input());
        let grid = expand_mundane_grid(&rooms, 0);
        let rows = grid.grid_strings();
        assert_eq!(rows[0], "##.####.####.####.####.##");
        assert_eq!(rows[1], "###.##..####..###..####.#");
        assert_eq!(rows[2], "..#....#....#....#....#..");
    }

    #[test]
    fn fast_solver_matches_brute_force() {
        let lines = input();
        let rooms = parse_rooms(&lines);
        for expansions in 0..=3 {
            let expected = brute_force(&rooms, expansions).unwrap_or(0);
            assert_eq!(
                puzzle_a(&lines, expansions),
                expected,
                "expansions = {}",
                expansions
            );
        }
    }

    #[test]
    fn full_size() {
        assert_eq!(puzzle_a(&input(), 8), 19472200);
    }
}
