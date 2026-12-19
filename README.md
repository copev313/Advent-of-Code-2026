# Advent of Code 2026

Rust solutions to the Advent of Code 2026 puzzles.

## Setup

Install Rust and Cargo using [rustup](https://rustup.rs/), then run `cargo test` from the repository root. The project uses the Rust 2024 edition.

## Project structure

- `src/` contains shared puzzle helpers.
- `solutions/` contains one Rust binary per day, with both puzzle parts together.
- `data/dayN/` contains `puzzle.md`, `example.txt`, and the personal `input.txt` for that day.
- `tests/` contains integration tests; day-specific unit tests can also live alongside solutions.
- `docs/` contains project notes and conventions.

## Starting a day

Copy `solutions/template.rs` to `solutions/day1.rs`, update the day number, and add a binary target to `Cargo.toml`:

```toml
[[bin]]
name = "day1"
path = "solutions/day1.rs"
```

Create `data/day1/input.txt` and add the puzzle input. Store examples in `data/day1/example.txt` and puzzle notes in `data/day1/puzzle.md` as needed. Run the solution with `cargo run --bin day1`. Repeat with the appropriate day number for later puzzles.

Use `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` to check changes. Shared input loading resolves paths relative to the repository, so binaries can be run from any working directory.
