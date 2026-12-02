use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Parses one container ID per non-empty line from the puzzle input.
fn parse_ids(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::parse::<u64>)
        .collect()
}

/// Counts how many times each container ID appears in `ids`.
fn count_frequencies(ids: &[u64]) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

/// Returns `(id, count)` pairs ordered from highest frequency to lowest,
/// breaking ties by ascending ID for deterministic output.
fn ranked_by_frequency(counts: &HashMap<u64, usize>) -> Vec<(u64, usize)> {
    let mut ranked: Vec<(u64, usize)> = counts.iter().map(|(&id, &count)| (id, count)).collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    ranked
}

/// Parses container IDs, counts frequencies, and returns `(id, count)` pairs
/// ranked from most frequent to least frequent, requiring at least 3 distinct IDs.
fn ranked_ids(input: &str) -> Result<Vec<(u64, usize)>, String> {
    let ids = parse_ids(input).map_err(|err| format!("Failed to parse container ID: {err}"))?;
    let counts = count_frequencies(&ids);
    let ranked = ranked_by_frequency(&counts);

    if ranked.len() < 3 {
        return Err(format!(
            "Expected at least 3 distinct container IDs, found {}",
            ranked.len()
        ));
    }

    Ok(ranked)
}

/// Multiplies the IDs in `entries` using `u128` to prevent overflow.
fn product_of_ids(entries: &[(u64, usize)]) -> Result<u128, String> {
    entries
        .iter()
        .try_fold(1_u128, |acc, &(id, _)| acc.checked_mul(u128::from(id)))
        .ok_or_else(|| "Product of the selected IDs overflowed u128".to_string())
}

/// Solves Day 1 Part 1 by multiplying the three most frequent container IDs.
fn part1(input: &str) -> Result<u128, String> {
    let ranked = ranked_ids(input)?;
    product_of_ids(&ranked[..3])
}

/// Solves Day 1 Part 2 by multiplying the three least frequent container IDs.
fn part2(input: &str) -> Result<u128, String> {
    let ranked = ranked_ids(input)?;
    product_of_ids(&ranked[ranked.len() - 3..])
}

/// Resolves `day01/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day01/`.
fn default_input_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt")
}

fn main() -> ExitCode {
    let input_path = std::env::args()
        .nth(1)
        .map_or_else(default_input_path, PathBuf::from);

    let input = match fs::read_to_string(&input_path) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!(
                "Could not read input file '{}': {err}\nPlace your puzzle input at '{}' or pass a path as the first argument.",
                input_path.display(),
                default_input_path().display()
            );
            return ExitCode::FAILURE;
        }
    };

    let answer1 = match part1(&input) {
        Ok(answer) => answer,
        Err(err) => {
            eprintln!("Failed to solve Part 1: {err}");
            return ExitCode::FAILURE;
        }
    };

    let answer2 = match part2(&input) {
        Ok(answer) => answer,
        Err(err) => {
            eprintln!("Failed to solve Part 2: {err}");
            return ExitCode::FAILURE;
        }
    };

    println!("Part 1: {answer1}");
    println!("Part 2: {answer2}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), Ok(186_276));
    }

    #[test]
    fn part1_handles_crlf_and_blank_lines() {
        let input = "\r\n  57 \r\n\r\n 57\r\n43\r\n\r\n 76  \r\n57\r\n43\r\n";
        assert_eq!(part1(input), Ok(186_276));
    }

    #[test]
    fn part1_errors_when_fewer_than_three_distinct_ids() {
        assert!(part1("").is_err());
        assert!(part1("10\n10\n20\n").is_err());
    }

    #[test]
    fn part1_handles_large_ids_without_overflow() {
        let input = "10000000\n10000001\n10000002\n";
        assert_eq!(part1(input), Ok(1_000_000_300_000_020_000_000));
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), Ok(193_050));
    }

    #[test]
    fn part2_errors_when_fewer_than_three_distinct_ids() {
        assert!(part2("").is_err());
        assert!(part2("10\n10\n20\n").is_err());
    }

    #[test]
    fn part2_handles_large_ids_without_overflow() {
        let input = "1\n1\n10000000\n10000001\n10000002\n";
        assert_eq!(part2(input), Ok(1_000_000_300_000_020_000_000));
    }
}
