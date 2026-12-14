# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) written in Rust (standard library only), organized as a Cargo workspace.

## Progress

| Day | Puzzle | Solution | Explanation | Stars |
| --- | --- | --- | --- | --- |
| 01 | [Dusty Shed](https://adventofcode.com/2026/day/1) | [`day01/src/main.rs`](day01/src/main.rs) | [`README`](day01/README.md) | ⭐⭐ |
| 02 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | [`day02/src/main.rs`](day02/src/main.rs) | [`README`](day02/README.md) | ⭐⭐ |
| 03 | [Foggy Forest](https://adventofcode.com/2026/day/3) | [`day03/src/main.rs`](day03/src/main.rs) | [`README`](day03/README.md) | ⭐⭐ |
| 04 | [Perilous Pier](https://adventofcode.com/2026/day/4) | [`day04/src/main.rs`](day04/src/main.rs) | [`README`](day04/README.md) | ⭐⭐ |
| 05 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | [`day05/src/main.rs`](day05/src/main.rs) | [`README`](day05/README.md) | ⭐⭐ |
| 06 | [Obscured Airfield](https://adventofcode.com/2026/day/6) | [`day06/src/main.rs`](day06/src/main.rs) | [`README`](day06/README.md) | ⭐⭐ |
| 07 | [Lava Flows](https://adventofcode.com/2026/day/7) | [`day07/src/main.rs`](day07/src/main.rs) | [`README`](day07/README.md) | ⭐⭐ |
| 08 | [Word Pass](https://adventofcode.com/2026/day/8) | [`day08/src/main.rs`](day08/src/main.rs) | [`README`](day08/README.md) | ⭐⭐ |
| 09 | [Peaceful Parlor](https://adventofcode.com/2026/day/9) | [`day09/src/main.rs`](day09/src/main.rs) | [`README`](day09/README.md) | ⭐⭐ |
| 10 | [Icy Expanse](https://adventofcode.com/2026/day/10) | [`day10/src/main.rs`](day10/src/main.rs) | [`README`](day10/README.md) | ⭐⭐ |
| 11 | [Sprawling Warehouse](https://adventofcode.com/2026/day/11) | [`day11/src/main.rs`](day11/src/main.rs) | [`README`](day11/README.md) | ⭐⭐ |
| 12 | [Unfathomable Workshop](https://adventofcode.com/2026/day/12) | [`day12/src/main.rs`](day12/src/main.rs) | [`README`](day12/README.md) | ⭐⭐ |

## Workspace Structure

```text
.
├── Cargo.toml        # Cargo workspace manifest (Rust 2024 edition)
├── day01/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day02/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day03/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day04/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day05/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day06/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day07/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day08/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day09/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day10/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
├── day11/
│   ├── Cargo.toml
│   ├── README.md     # Problem and solution notes (pt-BR)
│   ├── input.txt     # Puzzle input (gitignored)
│   └── src/main.rs
└── day12/
    ├── Cargo.toml
    ├── README.md     # Problem and solution notes (pt-BR)
    ├── input.txt     # Puzzle input (gitignored)
    └── src/main.rs
```

## Usage

### Prerequisites

- Rust toolchain supporting the **2024 edition** (Rust 1.85+).

### Puzzle Inputs

Personal puzzle inputs (`**/input.txt`) are excluded from version control via `.gitignore`. Place each day's input at `dayXX/input.txt` (resolved relative to the crate directory, so commands work from either the workspace root or a day folder), or pass a custom file path as the first argument.

### Running Solutions

```sh
# Run with the default input file (day01/input.txt)
cargo run -p day01

# Run with optimizations enabled
cargo run --release -p day01

# Run with a custom input file
cargo run -p day01 -- path/to/input.txt
```

### Running Tests

```sh
# Run tests for all days
cargo test

# Run tests for a specific day
cargo test -p day01
```
