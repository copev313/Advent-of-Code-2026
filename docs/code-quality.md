# Code quality standards

## Rust style

- Use `rustfmt` for formatting and address Clippy warnings. Choose descriptive names and keep functions focused.
- Document public helpers and explain assumptions or puzzle constraints that affect correctness.
- Prefer standard library types and explicit error handling; add dependencies when they provide a clear benefit.

Run the checks from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Daily solutions

- Use a feature branch per puzzle day, such as `feat/day1`, for both parts.
- Keep both parts in `solutions/dayN.rs`, using the day number without leading zeros. Register each file as a binary in `Cargo.toml`.
- Keep parsing and solving in functions that accept input explicitly so examples and personal inputs use the same logic. Explain non-obvious reasoning where useful.
- Copy `solutions/template.rs` when starting a day and update the day number and return types as needed.

## Shared code

- Put reusable helpers in `src/` as common needs emerge; keep puzzle-specific rules in the day's solution.
- Use `advent_of_code_2026::read_input(day)` to read `data/dayN/input.txt`. It resolves the path relative to the checkout and returns an I/O error if the file cannot be read.

## Tests

- Cover published examples for both parts and meaningful edge cases. Keep tests independent of network access.
- Place day-specific unit tests alongside the solution, or use integration tests in `tests/` for public shared interfaces.
- When practical, add regression tests for known answers to the local full input, accounting for its availability in other checkouts.
