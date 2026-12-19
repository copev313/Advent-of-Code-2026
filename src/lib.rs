//! Shared helpers for Advent of Code solutions.

use std::io;
use std::path::PathBuf;

/// Read a day's input from this checkout's `data/dayN` directory.
pub fn read_input(day: u8) -> io::Result<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(format!("day{day}"))
        .join("input.txt");
    std::fs::read_to_string(path)
}
