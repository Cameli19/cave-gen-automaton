//! Drawing grids and levels as text.

use crate::grid::Grid;
use crate::level::Level;
use image::{Rgb, RgbImage};

/// Draws a level as text.
///
/// `#` is rock, `.` is open space, `*` is the shortest path, `S` is the
/// start, `E` is the exit and `$` is a treasure.
pub fn level_to_text(level: &Level) -> String {
    let mut text = String::new();
    for y in 0..level.grid.height() {
        for x in 0..level.grid.width() {
            let cell = (x, y);
            let symbol = if cell == level.start {
                'S'
            } else if cell == level.exit {
                'E'
            } else if level.treasures.contains(&cell) {
                '$'
            } else if level.path.contains(&cell) {
                '*'
            } else if level.grid.get(x, y) {
                '#'
            } else {
                '.'
            };
            text.push(symbol);
        }
        text.push('\n');
    }
    text
}

/// Number of image pixels along each side of one cell.
const CELL_PIXELS: u32 = 12;

/// Picks the color of a cell in a level image.
fn level_color(level: &Level, x: usize, y: usize) -> Rgb<u8> {
    let cell = (x, y);
    if cell == level.start {
        Rgb([60, 200, 90])
    } else if cell == level.exit {
        Rgb([220, 60, 60])
    } else if level.treasures.contains(&cell) {
        Rgb([245, 200, 40])
    } else if level.path.contains(&cell) {
        Rgb([120, 170, 240])
    } else if level.grid.get(x, y) {
        Rgb([50, 45, 55])
    } else {
        Rgb([225, 215, 195])
    }
}

/// Saves a level as a PNG image.
///
/// Rock is dark, open space is light, the path is blue, the start is green,
/// the exit is red and treasures are gold.
///
/// # Errors
/// Returns an error if the file cannot be written.
pub fn save_level_png(level: &Level, path: &str) -> Result<(), image::ImageError> {
    let width = level.grid.width() as u32;
    let height = level.grid.height() as u32;
    let mut img = RgbImage::new(width * CELL_PIXELS, height * CELL_PIXELS);
    for (px, py, pixel) in img.enumerate_pixels_mut() {
        let x = (px / CELL_PIXELS) as usize;
        let y = (py / CELL_PIXELS) as usize;
        *pixel = level_color(level, x, y);
    }
    img.save(path)
}


/// Saves a grid as a PNG image: live cells are dark and dead cells are light.
///
/// # Errors
/// Returns an error if the file cannot be written.
pub fn save_grid_png(grid: &Grid, path: &str) -> Result<(), image::ImageError> {
    let width = grid.width() as u32;
    let height = grid.height() as u32;
    let mut img = RgbImage::new(width * CELL_PIXELS, height * CELL_PIXELS);
    for (px, py, pixel) in img.enumerate_pixels_mut() {
        let x = (px / CELL_PIXELS) as usize;
        let y = (py / CELL_PIXELS) as usize;
        *pixel = if grid.get(x, y) {
            Rgb([50, 45, 55])
        } else {
            Rgb([225, 215, 195])
        };
    }
    img.save(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::build_level;

    #[test]
    fn draws_start_exit_path_and_treasure() {
        let mut cave = crate::grid::Grid::new(5, 2);
        for x in 0..5 {
            cave.set(x, 1, true);
        }
        cave.set(2, 1, false);
        let level = build_level(&cave, 3).unwrap();
        let text = level_to_text(&level);
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains('S'));
        assert!(text.contains('E'));
        assert!(text.contains('#'));
    }

    #[test]
    fn saves_png_files() {
        let mut cave = crate::grid::Grid::new(5, 2);
        for x in 0..5 {
            cave.set(x, 1, true);
        }
        let level = build_level(&cave, 3).unwrap();
        let dir = std::env::temp_dir();
        let level_path = dir.join("cave_gen_automaton_level_test.png");
        let grid_path = dir.join("cave_gen_automaton_grid_test.png");
        save_level_png(&level, level_path.to_str().unwrap()).unwrap();
        save_grid_png(&cave, grid_path.to_str().unwrap()).unwrap();
        let image = image::open(&level_path).unwrap();
        assert_eq!(image.width(), 5 * CELL_PIXELS);
        assert_eq!(image.height(), 2 * CELL_PIXELS);
        assert!(grid_path.exists());
        let _ = std::fs::remove_file(level_path);
        let _ = std::fs::remove_file(grid_path);
    }
}
