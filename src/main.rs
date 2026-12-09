//! Command-line program for the cellular automaton.

use cave_gen_automaton::grid::Grid;
use cave_gen_automaton::level::build_level;
use cave_gen_automaton::render::{level_to_text, save_grid_png, save_level_png};
use cave_gen_automaton::rooms::find_rooms;
use cave_gen_automaton::rule::Rule;

/// Reads the command-line options and runs the chosen mode.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 || args.len() > 7 || (args[1] != "life" && args[1] != "cave") {
        println!("Welcome to the cellular automaton!");
        println!("Usage: cargo run -- MODE WIDTH HEIGHT ROUNDS SEED");
        println!("  MODE           life (Game of Life) or cave (cave generator)");
        println!("  WIDTH, HEIGHT  size of the grid, like 40 and 20");
        println!("  ROUNDS         how many rounds to play, like 5");
        println!("  SEED           any number; the same seed gives the same start");
        println!("  PNG            optional file name to save a picture, like cave.png");
        println!("Example: cargo run -- cave 40 20 5 42");
        return;
    }
    let width: usize = args[2].parse().unwrap_or(0);
    let height: usize = args[3].parse().unwrap_or(0);
    let rounds: usize = args[4].parse().unwrap_or(0);
    let seed: u64 = args[5].parse().unwrap_or(0);
    if width == 0 || height == 0 {
        println!("WIDTH and HEIGHT must be positive numbers.");
        return;
    }
    // An optional last option names a PNG file to save.
    let png = args.get(6).map(|name| name.as_str());
    if args[1] == "life" {
        run_life(width, height, rounds, seed, png);
    } else {
        run_cave(width, height, rounds, seed, png);
    }
}

/// Plays Game of Life from a random grid, printing every round.
fn run_life(width: usize, height: usize, rounds: usize, seed: u64, png: Option<&str>) {
    let rule = Rule::parse("B3/S23").expect("B3/S23 is a valid rule");
    let mut grid = Grid::random(width, height, 0.3, seed);
    println!("Round 0 ({} alive)", grid.count_alive());
    print!("{}", grid.to_text());
    for round in 1..=rounds {
        // Outside the grid counts as empty in Game of Life.
        grid = grid.step(&rule, false);
        println!();
        println!("Round {round} ({} alive)", grid.count_alive());
        print!("{}", grid.to_text());
    }

    if let Some(name) = png {
        match save_grid_png(&grid, name) {
            Ok(()) => println!("Saved {name}"),
            Err(error) => println!("Could not save {name}: {error}"),
        }
    }
}

/// Grows a cave from random noise, printing every round.
/// `#` is rock and `.` is open space.
fn run_cave(width: usize, height: usize, rounds: usize, seed: u64, png: Option<&str>) {
    let rule = Rule::parse("B5678/S45678").expect("B5678/S45678 is a valid rule");
    let mut grid = Grid::random(width, height, 0.45, seed);
    println!("Round 0");
    print!("{}", grid.to_text());
    for round in 1..=rounds {
        // Outside the grid counts as rock, so caves have closed walls.
        grid = grid.step(&rule, true);
        println!();
        println!("Round {round}");
        print!("{}", grid.to_text());
    }
    let total = width * height;
    let open = total - grid.count_alive();
    println!();
    println!("Open space: {:.1}%", 100.0 * open as f64 / total as f64);
    println!("Rooms: {}", find_rooms(&grid).len());

    match build_level(&grid, 5) {
        Some(level) => {
            println!();
            println!("Level (S start, E exit, * path, $ treasure):");
            print!("{}", level_to_text(&level));
            println!(
                "Shortest path: {} steps",
                level.path.len().saturating_sub(1)
            );
            println!("Treasures: {}", level.treasures.len());

            if let Some(name) = png {
                match save_level_png(&level, name) {
                    Ok(()) => println!("Saved {name}"),
                    Err(error) => println!("Could not save {name}: {error}"),
                }
            }
        }
        None => println!("This cave has no open space, so there is no level."),
    }
}
