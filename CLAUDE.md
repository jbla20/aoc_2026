# Advent of Code 2026 in Rust

This is a personal learning project: I'm learning Rust by solving Advent of Code 2026.
I have read chapters 1–3 of The Rust Programming Language. I come from C++ and Python,
so comparisons to those help.

## How to help

* Teach, don't solve. Explain concepts, compiler errors and idioms, and give hints, but
  don't write puzzle solutions or reveal answers unless I explicitly ask.
* When I'm debugging, help me find the cause myself (what to look at, how to use the
  tools); don't just point at the bug.
* Don't edit my `src/bin/dayNN.rs` files unless I ask. Show snippets in chat instead.
* Keep explanations practical: small snippets, why something works, and the gotchas
  that cause real bugs.
* Mention when something I wrote works but isn't idiomatic Rust, briefly.

## Project

See [README.md](README.md) for the layout and daily workflow. In short:

* `cargo new-day` creates the next `src/bin/dayNN.rs` from `templates/day.rs`.
* Each day's `main` calls `aoc2026::run(day, part1, part2)` (in `src/lib.rs`), which
  reads `inputs/dayNN.txt` and prints each part's answer and time.
* Inputs in `inputs/` are personal and gitignored; never print or share them.
* Test with `cargo test --bin dayNN`, run with `cargo run --release --bin dayNN`.
* Release builds keep debug info and overflow checks (see `Cargo.toml`).
