//! Turning a cave into a treasure level.

use crate::grid::Grid;
use crate::rooms::keep_largest_room;
use std::collections::VecDeque;

/// Computes how many steps it takes to walk from `start` to every open cell.
///
/// Walking moves up, down, left or right through open cells. The result is
/// indexed by `y * width + x`. Rock cells and cells that cannot be reached
/// are `None`. If `start` is outside the grid or in rock, every entry is
/// `None`.
pub fn distances_from(grid: &Grid, start: (usize, usize)) -> Vec<Option<usize>> {
    let width = grid.width();
    let mut dist = vec![None; width * grid.height()];
    if start.0 >= width || start.1 >= grid.height() || grid.get(start.0, start.1) {
        return dist;
    }
    let mut queue = VecDeque::new();
    dist[start.1 * width + start.0] = Some(0);
    queue.push_back((start.0, start.1, 0));
    while let Some((x, y, steps)) = queue.pop_front() {
        for (nx, ny) in grid.side_neighbors(x, y) {
            if !grid.get(nx, ny) && dist[ny * width + nx].is_none() {
                dist[ny * width + nx] = Some(steps + 1);
                queue.push_back((nx, ny, steps + 1));
            }
        }
    }
    dist
}

/// Picks the start: the first open cell in the leftmost column that has one.
/// Returns `None` if the grid has no open cells.
pub fn pick_start(grid: &Grid) -> Option<(usize, usize)> {
    for x in 0..grid.width() {
        for y in 0..grid.height() {
            if !grid.get(x, y) {
                return Some((x, y));
            }
        }
    }
    None
}

/// Picks the exit: the open cell that is farthest from `start` by walking.
/// If several cells tie, the first one found (top to bottom, left to right)
/// is used. Returns `None` if `start` is not an open cell.
pub fn pick_exit(grid: &Grid, start: (usize, usize)) -> Option<(usize, usize)> {
    let dist = distances_from(grid, start);
    let mut best: Option<(usize, usize)> = None;
    let mut best_steps = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if let Some(steps) = dist[y * grid.width() + x]
                && (best.is_none() || steps > best_steps)
            {
                best = Some((x, y));
                best_steps = steps;
            }
        }
    }
    best
}

/// Finds a shortest walk from `start` to `exit`, including both ends.
/// Returns an empty list if `exit` cannot be reached from `start`.
pub fn shortest_path(
    grid: &Grid,
    start: (usize, usize),
    exit: (usize, usize),
) -> Vec<(usize, usize)> {
    let width = grid.width();
    if exit.0 >= width || exit.1 >= grid.height() {
        return Vec::new();
    }
    let dist = distances_from(grid, start);
    let mut steps = match dist[exit.1 * width + exit.0] {
        Some(steps) => steps,
        None => return Vec::new(),
    };
    // Walk backwards from the exit, always stepping to a neighbor that is
    // one step closer to the start.
    let mut path = vec![exit];
    let mut current = exit;
    while steps > 0 {
        steps -= 1;
        for (nx, ny) in grid.side_neighbors(current.0, current.1) {
            if dist[ny * width + nx] == Some(steps) {
                current = (nx, ny);
                break;
            }
        }
        path.push(current);
    }
    path.reverse();
    path
}

/// Finds every dead end: an open cell with exactly one open neighbor
/// (up, down, left or right). Cells are listed top to bottom, left to right.
pub fn dead_ends(grid: &Grid) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.get(x, y) {
                continue;
            }
            let mut open_neighbors = 0;
            for (nx, ny) in grid.side_neighbors(x, y) {
                if !grid.get(nx, ny) {
                    open_neighbors += 1;
                }
            }
            if open_neighbors == 1 {
                result.push((x, y));
            }
        }
    }
    result
}

/// Finds nooks: open cells with at least four rock cells among their eight
/// surrounding cells, such as corners. Positions outside the grid count as
/// rock. Cells are listed top to bottom, left to right.
///
/// Caves made by cellular automata are smooth, so true dead ends are rare.
/// Nooks give treasures somewhere to hide anyway.
pub fn nooks(grid: &Grid) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if !grid.get(x, y) && grid.count_neighbors(x, y, true) >= 4 {
                result.push((x, y));
            }
        }
    }
    result
}

/// Chooses up to `max` treasure spots in dead ends and nooks.
///
/// The start and exit are never used, and neither are spots that cannot be
/// reached from `start`. The spots farthest from the start come first.
pub fn place_treasures(
    grid: &Grid,
    start: (usize, usize),
    exit: (usize, usize),
    max: usize,
) -> Vec<(usize, usize)> {
    let dist = distances_from(grid, start);
    let width = grid.width();
    let mut spots = dead_ends(grid);
    for cell in nooks(grid) {
        if !spots.contains(&cell) {
            spots.push(cell);
        }
    }
    let mut candidates: Vec<((usize, usize), usize)> = Vec::new();
    for cell in spots {
        if cell == start || cell == exit {
            continue;
        }
        if let Some(steps) = dist[cell.1 * width + cell.0] {
            candidates.push((cell, steps));
        }
    }
    // Farthest first. The sort is stable, so ties keep their scan order.
    candidates.sort_by_key(|candidate| std::cmp::Reverse(candidate.1));
    let mut treasures = Vec::new();
    for (cell, _) in candidates.into_iter().take(max) {
        treasures.push(cell);
    }
    treasures
}

/// A finished treasure level.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    /// The cave. Rock is alive (`true`) and open space is dead (`false`).
    /// Only one room is left open.
    pub grid: Grid,
    /// Where the player starts.
    pub start: (usize, usize),
    /// The exit, the farthest reachable cell from the start.
    pub exit: (usize, usize),
    /// A shortest walk from the start to the exit, including both ends.
    pub path: Vec<(usize, usize)>,
    /// Treasure spots.
    pub treasures: Vec<(usize, usize)>,
}

/// Builds a level from a cave.
///
/// Keeps only the largest room, then places the start, the exit, the
/// shortest path and up to `max_treasures` treasures. Returns `None` if the
/// cave has no open space.
pub fn build_level(cave: &Grid, max_treasures: usize) -> Option<Level> {
    let grid = keep_largest_room(cave);
    let start = pick_start(&grid)?;
    let exit = pick_exit(&grid, start)?;
    let path = shortest_path(&grid, start, exit);
    let treasures = place_treasures(&grid, start, exit, max_treasures);
    Some(Level {
        grid,
        start,
        exit,
        path,
        treasures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a grid from rows of text, with `#` for rock.
    fn grid_from(rows: &[&str]) -> Grid {
        let mut grid = Grid::new(rows[0].len(), rows.len());
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                grid.set(x, y, c == '#');
            }
        }
        grid
    }

    #[test]
    fn distances_along_a_corridor() {
        let grid = grid_from(&["...."]);
        let dist = distances_from(&grid, (0, 0));
        assert_eq!(dist, vec![Some(0), Some(1), Some(2), Some(3)]);
    }

    #[test]
    fn walls_block_the_way() {
        let grid = grid_from(&[".#.."]);
        let dist = distances_from(&grid, (0, 0));
        assert_eq!(dist, vec![Some(0), None, None, None]);
    }

    #[test]
    fn distance_goes_around_walls() {
        let grid = grid_from(&["...", "##.", "..."]);
        let dist = distances_from(&grid, (0, 0));
        assert_eq!(dist[2 * 3], Some(6));
    }

    #[test]
    fn start_is_in_the_leftmost_open_column() {
        let grid = grid_from(&["#..", "#.."]);
        assert_eq!(pick_start(&grid), Some((1, 0)));
        assert_eq!(pick_start(&grid_from(&["##"])), None);
    }

    #[test]
    fn exit_is_the_farthest_cell() {
        let grid = grid_from(&["...."]);
        assert_eq!(pick_exit(&grid, (0, 0)), Some((3, 0)));
    }

    #[test]
    fn path_goes_around_walls() {
        let grid = grid_from(&["...", "##.", "..."]);
        let path = shortest_path(&grid, (0, 0), (0, 2));
        assert_eq!(path.len(), 7);
        assert_eq!(path[0], (0, 0));
        assert_eq!(path[6], (0, 2));
        // Every step moves to a side neighbor.
        for pair in path.windows(2) {
            assert!(grid.side_neighbors(pair[0].0, pair[0].1).contains(&pair[1]));
        }
    }

    #[test]
    fn no_path_to_an_unreachable_exit() {
        let grid = grid_from(&[".#."]);
        assert!(shortest_path(&grid, (0, 0), (2, 0)).is_empty());
    }

    #[test]
    fn finds_dead_ends() {
        let grid = grid_from(&["....", "##.#"]);
        assert_eq!(dead_ends(&grid), vec![(0, 0), (3, 0), (2, 1)]);
    }

    #[test]
    fn finds_nooks() {
        let grid = grid_from(&["...", "...", "..."]);
        assert_eq!(nooks(&grid), vec![(0, 0), (2, 0), (0, 2), (2, 2)]);
    }

    #[test]
    fn treasures_skip_start_and_exit() {
        let grid = grid_from(&["....", "##.#"]);
        let treasures = place_treasures(&grid, (0, 0), (3, 0), 5);
        assert!(treasures.contains(&(2, 1)));
        assert!(!treasures.contains(&(0, 0)));
        assert!(!treasures.contains(&(3, 0)));
    }

    #[test]
    fn farthest_spots_get_treasure_first() {
        let grid = grid_from(&[".....", "#.#.#"]);
        let treasures = place_treasures(&grid, (0, 0), (4, 0), 1);
        assert_eq!(treasures, vec![(3, 1)]);
        assert!(place_treasures(&grid, (0, 0), (4, 0), 0).is_empty());
    }

    #[test]
    fn builds_a_level() {
        let cave = grid_from(&["....#.", "##..#.", "......"]);
        let level = build_level(&cave, 3).unwrap();
        assert_eq!(level.start, (0, 0));
        assert_eq!(level.path.first(), Some(&level.start));
        assert_eq!(level.path.last(), Some(&level.exit));
        assert!(!level.treasures.contains(&level.start));
        assert!(!level.treasures.contains(&level.exit));
    }

    #[test]
    fn solid_rock_has_no_level() {
        let cave = grid_from(&["###", "###"]);
        assert!(build_level(&cave, 3).is_none());
    }
}
