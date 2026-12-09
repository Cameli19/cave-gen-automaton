# cave-gen-automaton

**Author:** Camellia Tran
**Course:** CS523 Rust Programming, Portland State University
**Project:** A small Rust project that uses simple rules to create Game of Life patterns and cave maps.


## About

This project uses a grid of cells to create different patterns and cave-like levels. Each cell is either alive or dead. The cells follow a set of rules based on their eight neighboring cells. As the rules repeat, interesting patterns begin to appear.

The same program can create two different results just by changing the rules:
 
- **Game of Life (B3/S23):** Creates patterns that can stay still, blink on and off, or move across the grid.
- **Cave Generation (B5678/S45678):** Turns random cells into cave-like maps with open spaces, rooms, and tunnels.

The goal is to show how simple rules can create more complex results without telling each cell what the final map should look like.

In **life** mode the program runs Game of Life from a random starting grid and prints the number of live cells after every round. 

In **cave** mode it runs the cave rule, keeps only the largest connected room, picks a start, finds the exit (the reachable cell farthest from the start), draws the shortest path between them, and places treasures in dead ends and nooks. It then reports the percentage of open space, the number of rooms found, the length of the shortest path and the number of treasures. Output goes to the terminal as text and can also be saved as a PNG image.


## Features
 
- **Rule engine:** Run different cellular automata rules using B/S notation.
- **Game of Life:** Create and explore classic patterns.
- **Cave generation:** Turn random grids into cave-like maps.
- **Room detection:** Find connected open spaces and keep the largest room.
- **Level building:** Add a starting point, exit, shortest path, and treasures.
- **Random seed:** Use the same seed to recreate the same starting grid.
- **Output:** Display maps in the terminal and save them as PNG images.

## How It Works
 
Each cell looks at its eight neighbors and follows the selected rule.
 
For example, `B3/S23` means:
 
- An empty cell becomes alive if exactly 3 neighbors are alive.
- A living cell stays alive if it has 2 or 3 living neighbors.

Every cell updates at the same time. The process repeats for several rounds, and new patterns begin to form.
 
## Requirements
 
- Rust (stable, version 1.85 or newer, because the project uses the 2024 edition)
- Cargo

## Getting Started
 
Clone the repository:
 
```
git clone https://github.com/Cameli19/cave-gen-automaton.git
cd cave-gen-automaton
```
 
Build the project:
 
```
cargo build
```
 
Run the tests:
 
```
cargo test
```
 
Run the program. The arguments are `MODE WIDTH HEIGHT ROUNDS SEED [PNG]`, where `MODE` is `life` or `cave` and the PNG file name is optional:

```
cargo run --release -- cave 40 16 5 42
cargo run --release -- cave 40 16 5 42 my-cave.png
cargo run --release -- life 30 15 20 7
```

Run it with no arguments to see the usage message.

## Example

This command makes a cave 40 cells wide and 16 tall, runs the cave rule for 5 rounds with seed 42, and saves a picture:

```
cargo run --release -- cave 40 16 5 42 example-cave.png
```

After the rounds, the program prints a report and the finished level:

```
Open space: 57.3%
Rooms: 3

Level (S start, E exit, * path, $ treasure):
##########..###################$.$######
######.......#################.******E##
##............################.*......$#
#S.............##########...##.*......$#
#*.............#########.....##*.....$##
#*.............####..........##*....####
#*.............###...........##*...#####
#*******.......##...........###*...#####
#....##**..................###**..######
#...####**................####*..#######
#...#####***************..###**..#######
#....#####.........####*******...#######
#.....####........######.........#######
#.....####........#######........#######
#.....####.......#########......########
##...######.....########################
Shortest path: 54 steps
Treasures: 5
Saved example-cave.png
```

`#` is rock and `.` is open space. The same level as an image: the start is green, the exit is red, the path is blue and the treasures are gold.

![Example cave](example-cave.png)

The same seed always gives the same cave. A different seed gives a different one.

Game of Life works the same way and prints the number of live cells every round:

```
cargo run --release -- life 30 15 20 7
```

## Testing

The project has 36 unit tests, which run with `cargo test`. Each module has its own tests at the bottom of its file.

- **rule.rs** checks that `B3/S23` and the cave rule are read correctly and that bad rules, such as a missing `/` or a letter where a digit belongs, give an error.
- **grid.rs** checks neighbor counting in the middle, at edges and in corners, that cells outside the grid are safe to read, that the same seed gives the same grid and different seeds give different grids, and that fill amounts of 0 and 1 give empty and full grids. It also checks two known Game of Life patterns: a blinker that flips every round and a glider that moves diagonally.
- **rooms.rs** checks that separate rooms are found, that cells touching only at a corner are not connected, and that only the largest room is kept.
- **level.rs** checks distances around walls, the choice of start and exit, shortest paths (including a path that must detour around a wall and an exit that cannot be reached), dead ends, nooks and treasure placement.
- **render.rs** checks the text drawing, and that the PNG files are written with the right size. That test writes into the system temp folder and deletes its files, so the repo stays clean.

I also ran the program by hand with several seeds and checked the output by eye. For the final check I ran `cargo fmt` and `cargo clippy --all-targets`, which report no warnings, and `cargo test`, which passes all 36 tests.
 
## Project Structure
 
```
cave-gen-automaton/
├── src/
│   ├── lib.rs        # Library entry point and documentation
│   ├── rule.rs       # Reads and handles the rules
│   ├── grid.rs       # Creates and updates the grid
│   ├── rooms.rs      # Finds connected rooms
│   ├── level.rs      # Adds the start, exit, path, and treasures
│   ├── render.rs     # Displays and saves the maps
│   └── main.rs       # Runs the program
├── example-cave.png  # Example output
├── Cargo.toml
├── proposal.pdf      # Project proposal
├── LICENSE-MIT
└── LICENSE-APACHE
```
 
## Built With
 
- **Rust:** Main programming language.
- **rand:** Creates seeded random starting grids.
- **image:** Saves the maps as PNG files.
- **std::env::args:** Reads the command-line options from the standard library, so no extra crate is needed.
 

## What Worked, What Didn't, and Lessons Learned

**What worked.** 

The grid, the rule engine and the level builder fit together well as separate modules, so each one could be tested alone. Using a seed makes every result repeatable, which helped a lot when I was checking output. The Game of Life tests (a blinker and a glider) gave me confidence that the update rule is right before I built the cave features on top of it.

**What didn't work at first.**

- **The cave rule.** My proposal used `B5678/S5678`. On the first runs that gave about 84% open space, almost no walls. The rule I based it on counts the cell itself in its 3x3 block, but my code counts only the 8 neighbors. A live cell needs one fewer neighbor in my count to match, so the rule that works is `B5678/S45678`, which gives caves like the example above.
- **Treasures.** I first placed treasures only in dead ends (open cells with exactly one open neighbor). Smooth caves often have none, so some levels had zero treasures. I added nooks (open cells surrounded by at least 4 rock cells), and levels now get treasures.
- **Cave edges.** At first, cells outside the grid counted as empty, so the caves had open edges. Counting the outside as rock for caves (and as dead for Life) gives closed walls.
- **Command-line parsing.** My proposal listed `clap`. I used `std::env::args()` instead because the program has a few fixed arguments and I wanted to understand every line. The cost is a hand-written usage message and no named options.
- **The `rand` crate.** The version I used (0.10) has a different API than older tutorials show. `random_bool` needs `RngExt` imported, and I found that out from compiler errors.

**Lessons Learned**

- Start with small pieces, test them individually, and build on them one step at a time.
- `Result` and the `?` operator make error handling easier to read, while a custom error type helps provide clearer error messages.
- Both flood fill and breadth-first search use a list of cells to explore. Creating a helper to find the four neighboring cells made it easier to reuse the same logic for rooms, paths, and dead ends.
- `Clippy` and `cargo fmt` helped me catch style issues early, and committing after each step made it easier to track my progress and revisit earlier changes.


## Satisfaction and Future Improvements

I'm happy with how the project turned out, especially because I was able to get the entire process working from start to finish. Given a rule, the program generates a cave with a start, exit, path, and treasure. I also like that using the same seed produces the same result, making it easy to reproduce a level.

Things I would like to add:

- Let users pass the rule through the command line (for example, `--rule B5678/S45678`) instead of having it fixed for each mode.
- Use `clap` to support named options and automatically generate a `--help` message.
- Add optional wrapping edges for Game of Life.
- Improve treasure placement and add more level features, such as doors and enemies.
- Add colors and a larger-scale option for PNG output.


## My Contribution and Acknowledgements

I designed the project based on my original proposal and implemented the Rust rule engine, Game of Life simulation, and cave level generator. I also developed the algorithms for finding connected rooms, locating the start and exit, calculating the shortest path, and placing treasures.

**AI assistance.** 

I used Gemini to help brainstorm and plan test cases for the project. The implementation and testing were completed by me.

**Sources.**

- *The Rust Programming Language* book and the course notes (https://github.com/pdx-cs-rust/rust-course-notes).
- The RogueBasin article on cellular automata cave generation, for the cave rule idea.
- Conway's Game of Life and the B/S rule notation, for the rules.
- The documentation for the `rand` and `image` crates.
- Standard textbook flood fill and breadth-first searchx

## License
 
Licensed under either of
 
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.