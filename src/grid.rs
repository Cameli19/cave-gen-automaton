//! A rectangular grid of cells.
use crate::rule::Rule;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// A grid of cells. `true` means a cell is alive (filled).
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
}

impl Grid {
    /// Makes a grid of the given size with every cell dead.
    pub fn new(width: usize, height: usize) -> Grid {
        Grid {
            width,
            height,
            cells: vec![false; width * height],
        }
    }

    /// Makes a grid where each cell is alive with probability `fill`
    /// (0.0 to 1.0). The same `seed` always gives the same grid.
    pub fn random(width: usize, height: usize, fill: f64, seed: u64) -> Grid {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut grid = Grid::new(width, height);
        for y in 0..height {
            for x in 0..width {
                grid.set(x, y, rng.random_bool(fill));
            }
        }
        grid
    }

    /// Returns the number of columns.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the number of rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns whether the cell at column `x`, row `y` is alive.
    /// Positions outside the grid count as dead.
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.cells[y * self.width + x]
    }

    /// Sets the cell at column `x`, row `y`.
    /// Positions outside the grid are ignored.
    pub fn set(&mut self, x: usize, y: usize, alive: bool) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = alive;
        }
    }

    /// Counts the live cells among the 8 neighbors of `(x, y)`.
    /// Neighbors outside the grid count as alive if `outside_alive` is true.
    pub fn count_neighbors(&self, x: usize, y: usize, outside_alive: bool) -> usize {
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                let alive = if nx < 0
                    || ny < 0
                    || nx >= self.width as isize
                    || ny >= self.height as isize
                {
                    outside_alive
                } else {
                    self.get(nx as usize, ny as usize)
                };
                if alive {
                    count += 1;
                }
            }
        }
        count
    }

    /// Returns the cells directly above, below, left and right of `(x, y)`
    /// that are inside the grid.
    pub fn side_neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        if x > 0 {
            result.push((x - 1, y));
        }
        if x + 1 < self.width {
            result.push((x + 1, y));
        }
        if y > 0 {
            result.push((x, y - 1));
        }
        if y + 1 < self.height {
            result.push((x, y + 1));
        }
        result
    }

    /// Returns the next generation of this grid under `rule`.
    /// All cells update at once, based on this grid.
    /// Cells outside the grid count as alive if `outside_alive` is true.
    pub fn step(&self, rule: &Rule, outside_alive: bool) -> Grid {
        let mut next = Grid::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let alive = self.get(x, y);
                let neighbors = self.count_neighbors(x, y, outside_alive);
                next.set(x, y, rule.next_state(alive, neighbors));
            }
        }
        next
    }

    /// Turns the grid into text. Alive cells are '#', dead cells are '.'.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) {
                    text.push('#');
                } else {
                    text.push('.');
                }
            }
            text.push('\n');
        }
        text
    }

    /// Counts the live cells in the whole grid.
    pub fn count_alive(&self) -> usize {
        let mut count = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) {
                    count += 1;
                }
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_grid_is_all_dead() {
        let grid = Grid::new(3, 2);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        for y in 0..2 {
            for x in 0..3 {
                assert!(!grid.get(x, y));
            }
        }
    }

    #[test]
    fn set_and_get() {
        let mut grid = Grid::new(3, 2);
        grid.set(2, 1, true);
        assert!(grid.get(2, 1));
        // Other cells are unchanged. This catches swapped x and y.
        assert!(!grid.get(1, 2));
        assert!(!grid.get(0, 0));
        assert!(!grid.get(2, 0));
    }

    #[test]
    fn outside_the_grid_is_dead_and_safe() {
        let mut grid = Grid::new(3, 2);
        grid.set(3, 0, true); // ignored, must not panic
        grid.set(0, 2, true); // ignored, must not panic
        assert!(!grid.get(3, 0));
        assert!(!grid.get(0, 2));
        assert!(!grid.get(usize::MAX, usize::MAX));
    }

    #[test]
    fn neighbors_of_a_single_cell() {
        let mut grid = Grid::new(3, 3);
        grid.set(1, 1, true);
        assert_eq!(grid.count_neighbors(0, 0, false), 1);
        assert_eq!(grid.count_neighbors(1, 1, false), 0);
    }

    #[test]
    fn edges_use_the_outside_setting() {
        let grid = Grid::new(3, 3);
        assert_eq!(grid.count_neighbors(0, 0, false), 0);
        assert_eq!(grid.count_neighbors(0, 0, true), 5);
        assert_eq!(grid.count_neighbors(1, 1, true), 0);
    }

    #[test]
    fn full_grid_counts() {
        let mut grid = Grid::new(3, 3);
        for y in 0..3 {
            for x in 0..3 {
                grid.set(x, y, true);
            }
        }
        assert_eq!(grid.count_neighbors(1, 1, false), 8);
        assert_eq!(grid.count_neighbors(0, 0, false), 3);
    }

    #[test]
    fn blinker_flips_every_round() {
        let rule = Rule::parse("B3/S23").unwrap();
        let mut start = Grid::new(5, 5);
        start.set(1, 2, true);
        start.set(2, 2, true);
        start.set(3, 2, true);

        let after_one = start.step(&rule, false);
        // Now vertical.
        assert!(after_one.get(2, 1));
        assert!(after_one.get(2, 2));
        assert!(after_one.get(2, 3));
        assert!(!after_one.get(1, 2));
        assert!(!after_one.get(3, 2));

        // After a second round it is horizontal again.
        let after_two = after_one.step(&rule, false);
        assert_eq!(after_two, start);
    }

    #[test]
    fn text_output() {
        let mut grid = Grid::new(3, 2);
        grid.set(0, 0, true);
        grid.set(2, 1, true);
        assert_eq!(grid.to_text(), "#..\n..#\n");
    }

    #[test]
    fn same_seed_gives_same_grid() {
        let a = Grid::random(10, 8, 0.4, 42);
        let b = Grid::random(10, 8, 0.4, 42);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seed_gives_different_grid() {
        let a = Grid::random(10, 8, 0.4, 1);
        let b = Grid::random(10, 8, 0.4, 2);
        assert_ne!(a, b);
    }

    #[test]
    fn fill_extremes() {
        let empty = Grid::random(4, 4, 0.0, 7);
        let full = Grid::random(4, 4, 1.0, 7);
        for y in 0..4 {
            for x in 0..4 {
                assert!(!empty.get(x, y));
                assert!(full.get(x, y));
            }
        }
    }

    #[test]
    fn counts_alive_cells() {
        let mut grid = Grid::new(3, 3);
        assert_eq!(grid.count_alive(), 0);
        grid.set(0, 0, true);
        grid.set(2, 2, true);
        assert_eq!(grid.count_alive(), 2);
    }

    #[test]
    fn glider_moves_diagonally() {
        let rule = Rule::parse("B3/S23").unwrap();
        let mut grid = Grid::new(8, 8);
        // The five cells of a glider.
        grid.set(1, 0, true);
        grid.set(2, 1, true);
        grid.set(0, 2, true);
        grid.set(1, 2, true);
        grid.set(2, 2, true);

        for _ in 0..4 {
            grid = grid.step(&rule, false);
        }

        // The same shape, moved one cell right and one cell down.
        let mut expected = Grid::new(8, 8);
        expected.set(2, 1, true);
        expected.set(3, 2, true);
        expected.set(1, 3, true);
        expected.set(2, 3, true);
        expected.set(3, 3, true);
        assert_eq!(grid, expected);
    }

    #[test]
    fn side_neighbors_respect_edges() {
        let grid = Grid::new(3, 3);
        assert_eq!(grid.side_neighbors(1, 1).len(), 4);
        assert_eq!(grid.side_neighbors(0, 0).len(), 2);
        assert_eq!(grid.side_neighbors(2, 1).len(), 3);
    }
}
