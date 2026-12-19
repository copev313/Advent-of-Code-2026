# Project tools

## Rust and Cargo

Install Rust using [rustup](https://rustup.rs/). Cargo builds the project and runs its tests; the project uses the Rust 2024 edition.

| Command | Purpose |
| --- | --- |
| `cargo run --bin day1` | Run a registered daily solution. |
| `cargo test` | Run unit, integration, and documentation tests. |
| `cargo fmt --check` | Check formatting with rustfmt. |
| `cargo clippy --all-targets -- -D warnings` | Lint all configured targets. |

See the [code quality standards](code-quality.md) for solution and testing conventions.

## Advent of Code CLI

The optional [aoc-cli](https://github.com/scarvalhojr/aoc-cli) provides the `aoc` command. Consult its documentation for installation and authentication. Keep session cookies out of Git. Specify the year explicitly:

```sh
aoc read --year 2026 --day 1
aoc calendar --year 2026
mkdir -p data/day1
aoc download --year 2026 --day 1 \
  --puzzle-file data/day1/puzzle.md \
  --input-file data/day1/input.txt
```

Store published examples in `data/dayN/example.txt` for use in tests.

## CodeGraph

CodeGraph indexes code symbols and relationships in a local checkout. Run these commands from the repository root:

| Command | Purpose |
| --- | --- |
| `codegraph init .` | Initialize and index a fresh checkout. |
| `codegraph status .` | Inspect index status. |
| `codegraph sync .` | Update the index after changes. |
| `codegraph files --filter solutions` | List indexed solution files. |
| `codegraph query read_input` | Find matching symbols. |
| `codegraph node read_input --file src/lib.rs` | Inspect a symbol and its relationships. |
| `codegraph impact read_input --file src/lib.rs` | Explore the impact of changing a symbol. |

The local `.codegraph/` index is ignored by Git.
