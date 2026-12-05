//! Finding the separate rooms (connected open areas) of a cave.

use crate::grid::Grid;

/// Finds every room in the grid.
///
/// A room is a group of open (dead) cells connected by moving up, down,
/// left or right. Each room is returned as a list of its cells.
pub fn find_rooms(grid: &Grid) -> Vec<Vec<(usize, usize)>> {
    let width = grid.width();
    let height = grid.height();
    let mut visited = vec![false; width * height];
    let mut rooms = Vec::new();

    for y in 0..height {
        for x in 0..width {
            if grid.get(x, y) || visited[y * width + x] {
                continue;
            }
            // Found an open cell not in any room yet: flood fill from it.
            let mut room = Vec::new();
            let mut to_visit = vec![(x, y)];
            visited[y * width + x] = true;
            while let Some((cx, cy)) = to_visit.pop() {
                room.push((cx, cy));
                for (nx, ny) in grid.side_neighbors(cx, cy) {
                    if !grid.get(nx, ny) && !visited[ny * width + nx] {
                        visited[ny * width + nx] = true;
                        to_visit.push((nx, ny));
                    }
                }
            }
            rooms.push(room);
        }
    }
    rooms
}

/// Returns a copy of the grid where only the largest room is left open.
/// Every other open cell is filled with rock.
/// If two rooms are the same size, the one found first is kept.
pub fn keep_largest_room(grid: &Grid) -> Grid {
    let mut largest: Vec<(usize, usize)> = Vec::new();
    for room in find_rooms(grid) {
        if room.len() > largest.len() {
            largest = room;
        }
    }
    let mut result = Grid::new(grid.width(), grid.height());
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            result.set(x, y, true);
        }
    }
    for (x, y) in largest {
        result.set(x, y, false);
    }
    result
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
    fn finds_two_rooms() {
        let grid = grid_from(&["..#..", "..#..", "..#.."]);
        let rooms = find_rooms(&grid);
        assert_eq!(rooms.len(), 2);
        assert_eq!(rooms[0].len(), 6);
        assert_eq!(rooms[1].len(), 6);
    }

    #[test]
    fn diagonal_cells_are_not_connected() {
        let grid = grid_from(&[".#", "#."]);
        assert_eq!(find_rooms(&grid).len(), 2);
    }

    #[test]
    fn solid_rock_has_no_rooms() {
        let grid = grid_from(&["###", "###"]);
        assert!(find_rooms(&grid).is_empty());
    }

    #[test]
    fn keeps_only_the_largest_room() {
        let grid = grid_from(&["..#.", "..#.", "###."]);
        let result = keep_largest_room(&grid);
        // The 4-cell room on the left stays open.
        assert!(!result.get(0, 0));
        assert!(!result.get(1, 1));
        // The 3-cell room on the right is filled in.
        assert!(result.get(3, 0));
        assert!(result.get(3, 2));
        assert_eq!(find_rooms(&result).len(), 1);
    }
}
