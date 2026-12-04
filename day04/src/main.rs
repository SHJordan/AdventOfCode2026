use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Barcode color in the damaged container manifest (`r`, `o`, `y`, `g`, `b`, `v`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    /// Parses a known color character.
    fn from_char(ch: char) -> Result<Self, String> {
        match ch {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Invalid barcode character '{ch}'")),
        }
    }
}

/// Damaged shipping container barcode where `None` denotes an illegible `?` cell.
#[derive(Debug, PartialEq, Eq)]
struct Barcode {
    cells: Vec<Option<Color>>,
}

impl Barcode {
    /// Parses a single barcode cell (`?` for unknown or a known color character).
    fn parse_cell(ch: char) -> Result<Option<Color>, String> {
        match ch {
            '?' => Ok(None),
            _ => Color::from_char(ch).map(Some),
        }
    }

    /// Parses a single trimmed barcode line into known colors and wildcards.
    fn parse(line: &str) -> Result<Self, String> {
        if line.is_empty() {
            return Err("Barcode cannot be empty".to_string());
        }

        let cells = line
            .chars()
            .map(Self::parse_cell)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { cells })
    }

    /// Concatenates the entire input (ignoring ASCII whitespace) into a single barcode.
    fn parse_concatenated(input: &str) -> Result<Option<Self>, String> {
        let cells = input
            .chars()
            .filter(|ch| !ch.is_ascii_whitespace())
            .map(Self::parse_cell)
            .collect::<Result<Vec<_>, _>>()?;

        if cells.is_empty() {
            Ok(None)
        } else {
            Ok(Some(Self { cells }))
        }
    }

    /// Returns whether repeating a sequence of `period` instructions can reproduce
    /// every known color in `self`.
    fn has_period(&self, period: usize) -> bool {
        if period == 0 {
            return false;
        }

        // Every position `offset + m * period` shares the same instruction slot, so
        // all known cells in each residue class must agree on a single color.
        // Offsets >= len - period have at most one cell and cannot conflict.
        let check_limit = period.min(self.cells.len().saturating_sub(period));
        for offset in 0..check_limit {
            let mut expected: Option<Color> = None;
            let mut idx = offset;
            while idx < self.cells.len() {
                if let Some(color) = self.cells[idx] {
                    match expected {
                        Some(first) if first != color => return false,
                        None => expected = Some(color),
                        Some(_) => {}
                    }
                }
                idx += period;
            }
        }

        true
    }

    /// Returns the minimum number of printer instructions required for this barcode.
    fn min_instructions(&self) -> usize {
        (1..=self.cells.len())
            .find(|&period| self.has_period(period))
            .expect("full barcode length is always a valid period")
    }
}

/// Parses all non-empty barcode lines from the puzzle input.
fn parse_barcodes(input: &str) -> Result<Vec<Barcode>, String> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(Barcode::parse)
        .collect()
}

/// Solves Day 4 Part 1 by summing the minimum required instructions across all barcodes.
fn part1(input: &str) -> Result<u64, String> {
    let barcodes = parse_barcodes(input)?;
    barcodes.iter().try_fold(0_u64, |acc, barcode| {
        let len = u64::try_from(barcode.min_instructions())
            .map_err(|_| "Barcode instruction count overflowed u64".to_string())?;
        acc.checked_add(len)
            .ok_or_else(|| "Total instructions overflowed u64".to_string())
    })
}

/// Solves Day 4 Part 2 by concatenating all lines into one barcode and finding its minimum period.
fn part2(input: &str) -> Result<u64, String> {
    let Some(barcode) = Barcode::parse_concatenated(input)? else {
        return Ok(0);
    };

    u64::try_from(barcode.min_instructions())
        .map_err(|_| "Barcode instruction count overflowed u64".to_string())
}

/// Resolves `day04/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day04/`.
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
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    fn naive_min_instructions(barcode: &Barcode) -> usize {
        let n = barcode.cells.len();
        'periods: for period in 1..=n {
            for i in 0..n {
                let Some(left) = barcode.cells[i] else {
                    continue;
                };
                for j in (i + 1)..n {
                    let Some(right) = barcode.cells[j] else {
                        continue;
                    };
                    if left != right && (j - i) % period == 0 {
                        continue 'periods;
                    }
                }
            }
            return period;
        }
        n
    }

    fn build_witness(barcode: &Barcode, period: usize) -> Vec<Color> {
        (0..period)
            .map(|offset| {
                let mut idx = offset;
                while idx < barcode.cells.len() {
                    if let Some(color) = barcode.cells[idx] {
                        return color;
                    }
                    idx += period;
                }
                Color::Red
            })
            .collect()
    }

    #[test]
    fn part1_matches_walkthrough_examples() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (line, expected) in cases {
            assert_eq!(part1(line), Ok(expected), "failed for {line}");
        }

        assert_eq!(part1(EXAMPLE), Ok(16));
    }

    #[test]
    fn part1_catches_non_adjacent_conflicts_across_wildcards() {
        let cases = [
            ("r?b", 3),
            ("r??b", 2),
            ("r???b", 3),
            ("r????b", 2),
            ("r?g?r?b", 5),
            ("o?v?y?r", 5),
        ];

        for (line, expected) in cases {
            assert_eq!(part1(line), Ok(expected), "failed for {line}");
        }
    }

    #[test]
    fn part1_handles_edge_cases() {
        assert_eq!(part1("r"), Ok(1));
        assert_eq!(part1("?"), Ok(1));
        assert_eq!(part1("roygbv"), Ok(6));
        assert_eq!(part1(""), Ok(0));
        assert_eq!(part1("   \r\n\r\n  "), Ok(0));
        assert_eq!(part1("\r\n  ?rv \r\n\r\n  ???  \r\n"), Ok(3));
    }

    #[test]
    fn part1_errors_on_invalid_character() {
        assert_eq!(
            part1("r?x"),
            Err("Invalid barcode character 'x'".to_string())
        );
        assert_eq!(Barcode::parse(""), Err("Barcode cannot be empty".to_string()));
    }

    #[test]
    fn min_instructions_matches_conflict_pair_reference_and_witness() {
        let samples = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
            "r?b",
            "r??b",
            "r???b",
            "r????b",
            "r?g?r?b",
            "o?v?y?r",
            "r??r",
            "b?",
            "????rv",
            "yr",
            "??",
            "?????",
            "???????y",
            "?g??v??",
            "??y??y",
            "????yy?",
            "???g??",
            "rbv?rbv?rb",
        ];

        for line in samples {
            let barcode = Barcode::parse(line).expect("valid barcode");
            let period = barcode.min_instructions();
            assert_eq!(
                period,
                naive_min_instructions(&barcode),
                "mismatch for {line}"
            );

            let witness = build_witness(&barcode, period);
            assert_eq!(witness.len(), period);
            for (idx, cell) in barcode.cells.iter().enumerate() {
                if let Some(expected) = cell {
                    assert_eq!(
                        witness[idx % period],
                        *expected,
                        "witness failed at index {idx} for {line}"
                    );
                }
            }
        }
    }

    const PART2_EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_matches_walkthrough_example() {
        let joined = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(part2(PART2_EXAMPLE), Ok(16));
        assert_eq!(part2(joined), Ok(16));

        let barcode = Barcode::parse_concatenated(PART2_EXAMPLE)
            .expect("valid barcode")
            .expect("non-empty barcode");
        assert_eq!(naive_min_instructions(&barcode), 16);

        let witness = Barcode::parse("rrovbrgogryybvro").expect("valid witness");
        assert_eq!(witness.cells.len(), 16);
        for (idx, cell) in barcode.cells.iter().enumerate() {
            if let Some(expected) = cell {
                assert_eq!(
                    witness.cells[idx % 16],
                    Some(*expected),
                    "witness mismatch at index {idx}"
                );
            }
        }
    }

    #[test]
    fn part2_handles_edge_cases() {
        assert_eq!(part2(""), Ok(0));
        assert_eq!(part2("   \r\n\r\n  "), Ok(0));
        assert_eq!(part2("\r\n  r? \r\n\r\n ?r \r\n"), Ok(1));
        assert_eq!(part2("\r\n  r? \r\n\r\n ?b \r\n"), Ok(2));
        assert_eq!(part2("??\n???\n?"), Ok(1));
        assert_eq!(part2("??\n?b?\n?"), Ok(1));
    }

    #[test]
    fn part2_errors_on_invalid_character() {
        assert_eq!(
            part2("rro??\n?x\n"),
            Err("Invalid barcode character 'x'".to_string())
        );
    }
}
