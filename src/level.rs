//! Turning a cave into a treasure level.

use crate::grid::Grid;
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
}
