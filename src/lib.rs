//! Helpers shared by every day. Each day is its own binary in `src/bin/`.

use std::fmt::Display;
use std::fs;
use std::time::Instant;

/// Reads `inputs/dayNN.txt` from the project root.
///
/// Panics with the path in the message if the file is missing, which is fine
/// for puzzle code: there is nothing sensible to do without the input.
pub fn read_input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {path}: {e}"))
}

/// Reads the day's input, then runs and times both parts.
///
/// Call it from a day's `main`: `aoc2026::run(1, part1, part2);`
/// The answers can be any type that can be printed (`i64`, `u64`, `String`, ...).
pub fn run<A: Display, B: Display>(day: u8, part1: fn(&str) -> A, part2: fn(&str) -> B) {
    let input = read_input(day);
    println!("Day {day:02}");
    timed(1, || part1(&input));
    timed(2, || part2(&input));
}

/// Calls `solve`, then prints its answer and how long it took.
fn timed<T: Display>(part: u8, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    let elapsed = start.elapsed();
    println!("  Part {part}: {answer:<20} ({elapsed:.2?})");
}
