// Contains common implementations of things we might need to speed up results
// These are based on https://idiomatic-rust-snippets.org
use std::collections::{HashMap, HashSet, VecDeque};

type DataType = u32;
type PathType = Vec<DataType>;
type PathBuilderType = HashMap<DataType, DataType>;
type QueueType = VecDeque<DataType>;
type VisitType = HashSet<DataType>;
type GraphType = HashMap<DataType, Vec<DataType>>;
type StackType = Vec<DataType>;

fn build_path(start: DataType, end: DataType, parent: &PathBuilderType) -> PathType {
    // Go from end to start by going back in parent
    let mut path = vec![end];
    let mut curr = end;
    while curr != start {
        match parent.get(&curr) {
            Some(&prev) => {
                println!("Reproducing path found {} -> {}", curr, prev);
                path.push(prev);
                curr = prev;
            }
            None => break,
        }
    }
    path.reverse();
    return path;
}

fn visit(node: DataType) {
    println!("Visited {}", node);
}

fn basic_graph() -> GraphType {
    let mut graph = GraphType::new();
    graph.insert(1, vec![2, 3, 5]);
    graph.insert(2, vec![4, 5]);
    graph.insert(3, vec![6, 7]);
    graph.insert(4, vec![]);
    graph.insert(5, vec![6]);
    graph.insert(6, vec![]);
    graph.insert(7, vec![]);

    return graph;
}

pub fn bfs() -> (DataType, PathType) {
    let graph = basic_graph();

    let start = 1;
    let mut visited = VisitType::new();
    let mut queue = QueueType::new();
    let mut result = start;
    let mut parent = PathBuilderType::new();
    queue.push_back(start);

    // for this example we just set the last node we did anything on as the result

    while let Some(node) = queue.pop_front() {
        if visited.insert(node) {
            result = node;
            visit(node);

            if let Some(neighbors) = graph.get(&node) {
                for &neighbor in neighbors {
                    parent.insert(neighbor, node);
                    queue.push_back(neighbor);
                }
            }
        }
    }
    let result_path = build_path(start, result, &parent);
    return (result, result_path);
}

pub fn dfs() -> (DataType, PathType) {
    let graph = basic_graph();

    let start = 1;
    let mut stack = StackType::new();
    let mut visited = VisitType::new();
    let mut result = start;
    let mut parent = PathBuilderType::new();

    stack.push(start);

    // for this example we just set the last node we did anything on as the result

    while let Some(node) = stack.pop() {
        if visited.insert(node) {
            visit(node);
            result = node;

            if let Some(neighbors) = graph.get(&node) {
                for &neighbor in neighbors {
                    parent.insert(neighbor, node);
                    stack.push(neighbor);
                }
            }
        }
    }
    let result_path = build_path(start, result, &parent);
    return (result, result_path);
}

pub fn binary_search(arr: &[DataType], target: DataType) -> Option<usize> {
    // ARRAY MUST BE SORTED
    let mut low = 0;
    let mut high = arr.len() - 1;

    while low <= high {
        let mid = (low + high) / 2;
        visit(arr[mid]);
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    return None;
}

// Dynamic programming example, Longest common subsequence
// this includes deletion, eg not good for finding with no deletions
pub fn lcs(first_string: &str, second_string: &str) -> String {
    let first_len = first_string.len();
    let second_len = second_string.len();
    let first_string_chars: Vec<char> = first_string.chars().collect();
    let second_string_chars: Vec<char> = second_string.chars().collect();

    // dp[i][j] = length of the LCS first_string[0..i-1], second_string[0..j-1]
    let mut dp = vec![vec![0; second_len + 1]; first_len + 1];

    for i in 1..=first_len {
        for j in 1..=second_len {
            // If characters match, increment diagonal
            if first_string_chars[i - 1] == second_string_chars[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                // Take maximum from left or top cell
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }

    // Reconstruct the LCS from the dp table
    let mut lcs = String::new();
    let (mut i, mut j) = (first_len, second_len);
    while i > 0 && j > 0 {
        if first_string_chars[i - 1] == second_string_chars[j - 1] {
            lcs.push(first_string_chars[i - 1]);
            i -= 1;
            j -= 1;
        } else if dp[i - 1][j] > dp[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }

    return lcs.chars().rev().collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bfs() {
        assert_eq!(bfs(), (7, vec![1, 3, 7]));
    }

    #[test]
    fn test_dfs() {
        assert_eq!(dfs(), (4, vec![1, 2, 4]));
    }

    #[test]
    fn test_binary_search() {
        assert_eq!(binary_search(&[1, 2, 3, 4, 5], 4), (Some(3)));
        assert_eq!(binary_search(&[1, 2, 3, 4, 5], 7), (None));
    }

    #[test]
    fn test_lcs() {
        assert_eq!(lcs("foo", "bar"), (""));
        assert_eq!(lcs("ABCBDAB", "BDCAB"), ("BDAB"));
    }
}
