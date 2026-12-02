use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CYCLE_LEN: u64 = 6;

/// Waypoint color in the repeating 6-waypoint pattern (`roygbv`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    /// Parses a single waypoint color character from the robot's program.
    fn from_char(ch: char) -> Result<Self, String> {
        match ch {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Invalid waypoint color '{ch}'")),
        }
    }

    /// Computes the forward distance from `self` to the very next `next` waypoint.
    const fn distance_to(self, next: Self) -> u64 {
        let delta = (next as u64 + CYCLE_LEN - self as u64) % CYCLE_LEN;
        if delta == 0 { CYCLE_LEN } else { delta }
    }

    /// Returns the waypoint reached by moving `steps` forward from `self`.
    const fn advance(self, steps: u64) -> Self {
        Self::ALL[(self.index() + steps as usize) % Self::ALL.len()]
    }
}

/// Parses the robot's waypoint program, ignoring any ASCII whitespace.
fn parse_program(input: &str) -> Result<Vec<Color>, String> {
    input
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .map(Color::from_char)
        .collect()
}

/// Solves Day 2 Part 1 by summing the distance traveled starting from a red waypoint.
fn part1(input: &str) -> Result<u64, String> {
    let program = parse_program(input)?;
    let mut current = Color::Red;
    let mut total_distance = 0_u64;

    for next in program {
        total_distance = total_distance
            .checked_add(current.distance_to(next))
            .ok_or_else(|| "Total distance overflowed u64".to_string())?;
        current = next;
    }

    Ok(total_distance)
}

/// Solves Day 2 Part 2 by greedily picking the remaining color furthest from the current waypoint.
fn part2(input: &str) -> Result<u64, String> {
    let program = parse_program(input)?;
    let mut counts = [0_u64; 6];
    for color in program {
        counts[color.index()] += 1;
    }

    let mut current = Color::Red;
    let mut total_distance = 0_u64;

    loop {
        let Some((step, next)) = (1..=CYCLE_LEN).rev().find_map(|step| {
            let candidate = current.advance(step);
            (counts[candidate.index()] > 0).then_some((step, candidate))
        }) else {
            break;
        };

        let remaining = counts[next.index()] - 1;
        let same_color_distance = remaining
            .checked_mul(CYCLE_LEN)
            .ok_or_else(|| "Total distance overflowed u64".to_string())?;
        let batch_distance = step
            .checked_add(same_color_distance)
            .ok_or_else(|| "Total distance overflowed u64".to_string())?;
        total_distance = total_distance
            .checked_add(batch_distance)
            .ok_or_else(|| "Total distance overflowed u64".to_string())?;
        counts[next.index()] = 0;
        current = next;
    }

    Ok(total_distance)
}

/// Resolves `day02/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day02/`.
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

    #[test]
    fn part1_matches_walkthrough_example() {
        assert_eq!(part1("obbvb"), Ok(16));
    }

    #[test]
    fn part1_matches_additional_examples() {
        assert_eq!(part1("roygbv"), Ok(11));
        assert_eq!(part1("vbgyor"), Ok(30));
        assert_eq!(part1("vvvvvv"), Ok(35));
    }

    #[test]
    fn part1_handles_single_step_from_red() {
        assert_eq!(part1("o"), Ok(1));
        assert_eq!(part1("r"), Ok(6));
        assert_eq!(part1("v"), Ok(5));
    }

    #[test]
    fn part1_handles_empty_and_whitespace_inputs() {
        assert_eq!(part1(""), Ok(0));
        assert_eq!(part1("  obbvb\r\n"), Ok(16));
    }

    #[test]
    fn part1_errors_on_invalid_color() {
        assert_eq!(part1("obx"), Err("Invalid waypoint color 'x'".to_string()));
    }

    #[test]
    fn part2_matches_walkthrough_example() {
        assert_eq!(part2("rybryb"), Ok(32));
    }

    #[test]
    fn part2_matches_additional_examples() {
        assert_eq!(part2("vrvbvg"), Ok(33));
        assert_eq!(part2("groovyyoyo"), Ok(55));
        assert_eq!(part2("roygbvroygbvroygbv"), Ok(103));
    }

    #[test]
    fn part2_handles_edge_cases() {
        assert_eq!(part2(""), Ok(0));
        assert_eq!(part2("o"), Ok(1));
        assert_eq!(part2("vv"), Ok(11));
        assert_eq!(part2("rrr"), Ok(18));
        assert_eq!(part2("  rybryb\r\n"), Ok(32));
        assert_eq!(part2("obx"), Err("Invalid waypoint color 'x'".to_string()));
    }
}
