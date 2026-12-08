# Advent of Code 2026 in Rust

Learning Rust by solving [Advent of Code 2026](https://adventofcode.com/2026).

## Setup (once)

1. Install Rust with rustup:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup default stable
   ```
2. In VS Code, install the **rust-analyzer** extension. If it reports errors after
   installing Rust, run **rust-analyzer: Restart server** from the command palette.

## Layout

```
Cargo.toml          one package, named aoc2026
.cargo/config.toml  defines the `cargo new-day` command
src/lib.rs          shared helpers: read_input(day) and run(day, part1, part2)
src/bin/dayNN.rs    one program per day; Cargo finds these automatically
src/bin/new_day.rs  the generator behind `cargo new-day`
templates/day.rs    what each new day starts from
inputs/dayNN.txt    puzzle inputs (gitignored: Advent of Code asks you not to share them)
```

Each day's `main` calls `aoc2026::run`, which reads the input and prints both answers
with how long each part took:

```
Day 01
  Part 1: 12345                (82.32µs)
  Part 2: 67890                (63.85µs)
```

## Each day

1. **Create the day's file:**
   ```bash
   cargo new-day
   ```
   This creates the day after the highest existing `src/bin/dayNN.rs` from
   `templates/day.rs`. Use `cargo new-day 5` for a specific day. It never overwrites
   an existing file.
2. **Save the input.** Copy your puzzle input from the website into `inputs/day02.txt`.
3. **Add the example as a test.** Paste the puzzle's example into `EXAMPLE` and put
   its expected answer in `assert_eq!`. Don't indent the pasted lines: the spaces
   end up in the string.
4. **Solve until the test passes:**
   ```bash
   cargo test --bin day02
   ```
5. **Get the real answer:**
   ```bash
   cargo run --release --bin day02
   ```
6. **Tidy up with clippy.** It suggests more idiomatic Rust:
   ```bash
   cargo clippy
   ```

## Handy commands

| Command | What it does |
|---|---|
| `cargo test --bin day02 part1` | Run only tests whose name contains `part1` |
| `cargo test --bin day02 -- --nocapture` | Run tests and show `println!`/`dbg!` output |
| `cargo run --bin day02` | Debug build: slower, but quicker to compile |
| `cargo fmt` | Format all code |
| `rustup doc --std` | Open the standard library docs offline |

## Things to remember

- Use `i64`/`u64` for answers; they get big. Overflow panics in debug and in release
  (release overflow checks are on in `Cargo.toml`).
- Use `--release` if a solution seems slow. Debug builds can be 10–50× slower, so
  only compare timings from release runs.
- Trim lines before parsing (`line.trim().parse()`) and index arrays with `usize`.
- Reading: [The Rust Book](https://doc.rust-lang.org/book/) chapter 8 covers `Vec`,
  `String` and `HashMap`; [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
  is good for quick lookups.
