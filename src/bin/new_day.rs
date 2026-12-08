//! Creates the next day's solution file from `templates/day.rs`.
//!
//! `cargo new-day` creates the day after the highest existing `src/bin/dayNN.rs`.
//! `cargo new-day 5` creates day 5.

use std::fs;
use std::path::Path;
use std::process;

/// The template is read at compile time and baked into this program.
const TEMPLATE: &str = include_str!("../../templates/day.rs");

fn main() {
    let bin_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin");

    let day: u8 = match std::env::args().nth(1) {
        Some(arg) => arg
            .parse()
            .expect("the day must be a number, e.g. `cargo new-day 5`"),
        None => next_day(&bin_dir),
    };

    let path = bin_dir.join(format!("day{day:02}.rs"));
    if path.exists() {
        eprintln!("{} already exists, so nothing was created", path.display());
        process::exit(1);
    }

    let code = TEMPLATE.replace("{{DAY}}", &day.to_string());
    fs::write(&path, code).expect("could not write the new day's file");

    println!("Created src/bin/day{day:02}.rs");
    println!("Next:");
    println!("  1. Save https://adventofcode.com/2026/day/{day}/input as inputs/day{day:02}.txt");
    println!("  2. Paste the example into EXAMPLE and its answer into the test");
    println!("  3. cargo test --bin day{day:02}");
}

/// One more than the highest `dayNN.rs` in `src/bin`, or 1 if there is none.
fn next_day(bin_dir: &Path) -> u8 {
    fs::read_dir(bin_dir)
        .expect("could not read src/bin")
        .filter_map(|entry| {
            // Each `?` here gives up on this file (returns None) if a step fails,
            // e.g. a file name that isn't dayNN.rs.
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_prefix("day")?
                .strip_suffix(".rs")?
                .parse::<u8>()
                .ok()
        })
        .max()
        .map_or(1, |highest| highest + 1)
}
