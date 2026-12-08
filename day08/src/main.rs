use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PART2_START_OFFSET: u64 = 100_000_000_000_000;

/// Parsed input parameters for Day 8 ("Word Pass").
#[derive(Debug, Clone, PartialEq, Eq)]
struct PuzzleInput {
    seed: String,
    password_start: u64,
    password_length: usize,
}

/// Parses the Elves' seed and password parameters from the input text.
fn parse_input(input: &str) -> Result<PuzzleInput, String> {
    let mut seed: Option<String> = None;
    let mut password_start: Option<u64> = None;
    let mut password_length: Option<usize> = None;

    for (line_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = line_idx + 1;

        if let Some(raw_seed) = line.strip_prefix("Seed:") {
            if seed.is_some() {
                return Err(format!("Line {line_no}: duplicate 'Seed' field"));
            }
            let value = raw_seed.trim();
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_alphabetic()) {
                return Err(format!(
                    "Line {line_no}: seed must be a non-empty ASCII alphabetic string, got '{value}'"
                ));
            }
            seed = Some(value.to_string());
        } else if let Some(raw_start) = line.strip_prefix("Password start:") {
            if password_start.is_some() {
                return Err(format!("Line {line_no}: duplicate 'Password start' field"));
            }
            let value_str = raw_start.trim();
            let value = value_str.parse::<u64>().map_err(|_| {
                format!("Line {line_no}: invalid 'Password start' integer '{value_str}'")
            })?;
            if value == 0 {
                return Err(format!(
                    "Line {line_no}: 'Password start' must be at least 1 (1-based)"
                ));
            }
            password_start = Some(value);
        } else if let Some(raw_length) = line.strip_prefix("Password length:") {
            if password_length.is_some() {
                return Err(format!("Line {line_no}: duplicate 'Password length' field"));
            }
            let value_str = raw_length.trim();
            let value = value_str.parse::<usize>().map_err(|_| {
                format!("Line {line_no}: invalid 'Password length' integer '{value_str}'")
            })?;
            if value == 0 {
                return Err(format!(
                    "Line {line_no}: 'Password length' must be at least 1"
                ));
            }
            password_length = Some(value);
        } else {
            return Err(format!("Line {line_no}: unrecognized line '{line}'"));
        }
    }

    let seed = seed.ok_or_else(|| "Missing 'Seed' field".to_string())?;
    let password_start =
        password_start.ok_or_else(|| "Missing 'Password start' field".to_string())?;
    let password_length =
        password_length.ok_or_else(|| "Missing 'Password length' field".to_string())?;

    let len_u64 = u64::try_from(password_length)
        .map_err(|_| "Password length does not fit in u64".to_string())?;
    (password_start - 1)
        .checked_add(len_u64)
        .ok_or_else(|| "Password range overflows u64".to_string())?;

    Ok(PuzzleInput {
        seed,
        password_start,
        password_length,
    })
}

/// Computes the 0-based character at `index` in the extended string without
/// materializing intermediate steps.
///
/// Step `n` (1-based) takes the string of length `L_0 + n*(n - 1)/2` and appends
/// the `n` characters at 0-based `[n - 1 .. 2*n - 1]` in reverse order.
fn char_at(seed: &[u8], index: u64) -> Result<u8, String> {
    if seed.is_empty() {
        return Err("Seed must not be empty".to_string());
    }
    // A 1-char seed can complete step 1 (length 2), but step 2 requires 3 chars.
    if seed.len() == 1 && index >= 2 {
        return Err(
            "Seed of length 1 cannot be extended to step 2 or beyond".to_string(),
        );
    }

    let seed_len = u64::try_from(seed.len())
        .map_err(|_| "Seed length does not fit in u64".to_string())?;
    let mut idx = index;

    while idx >= seed_len {
        let d = u128::from(idx - seed_len);
        // Find unique n >= 1 with n*(n - 1)/2 <= d < n*(n + 1)/2.
        let s = (8 * d + 1).isqrt();
        let n = (s + 1) / 2;
        let prev_tri = (n - 1) * n / 2;
        let prev_len = u128::from(seed_len) + prev_tri;
        if 2 * n - 1 > prev_len {
            return Err(format!(
                "Step {n} requires {} characters, but string only has {prev_len}",
                2 * n - 1
            ));
        }
        let offset = d - prev_tri;
        let source = (2 * n - 2) - offset;
        idx = u64::try_from(source)
            .map_err(|_| "Mapped source index overflows u64".to_string())?;
    }

    Ok(seed[idx as usize])
}

/// Extracts the password specified by `puzzle`.
fn solve_password(puzzle: &PuzzleInput) -> Result<String, String> {
    let seed_bytes = puzzle.seed.as_bytes();
    if seed_bytes.is_empty() {
        return Err("Seed must not be empty".to_string());
    }

    let start_zero = puzzle.password_start - 1;
    let len_u64 = u64::try_from(puzzle.password_length)
        .map_err(|_| "Password length does not fit in u64".to_string())?;
    let required_len = start_zero
        .checked_add(len_u64)
        .ok_or_else(|| "Password range overflows u64".to_string())?;

    if seed_bytes.len() == 1 && required_len > 2 {
        return Err(
            "Seed of length 1 cannot be extended to cover the requested password".to_string(),
        );
    }

    let mut out = String::with_capacity(puzzle.password_length);
    for offset in 0..len_u64 {
        let ch = char_at(seed_bytes, start_zero + offset)?;
        out.push(ch as char);
    }
    Ok(out)
}

/// Solves Day 8 Part 1 from puzzle input text.
fn part1(input: &str) -> Result<String, String> {
    let puzzle = parse_input(input)?;
    solve_password(&puzzle)
}

/// Solves Day 8 Part 2 by shifting `Password start` by `PART2_START_OFFSET`.
fn part2(input: &str) -> Result<String, String> {
    let mut puzzle = parse_input(input)?;
    puzzle.password_start = puzzle
        .password_start
        .checked_add(PART2_START_OFFSET)
        .ok_or_else(|| "Part 2 password start overflows u64".to_string())?;
    solve_password(&puzzle)
}

/// Resolves `day08/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day08/`.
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
Seed: abcde
Password start: 60
Password length: 8";

    /// Independent forward simulation reference that materializes the string step by step.
    fn extend_forward(seed: &[u8], target_len: usize) -> Result<Vec<u8>, String> {
        if seed.is_empty() {
            return Err("Seed must not be empty".to_string());
        }
        let mut s = seed.to_vec();
        let mut step = 1usize;
        while s.len() < target_len {
            let end = 2 * step - 1;
            if end > s.len() {
                return Err(format!(
                    "Step {step} requires {end} characters, but string only has {}",
                    s.len()
                ));
            }
            let start = step - 1;
            for idx in (start..end).rev() {
                s.push(s[idx]);
            }
            step += 1;
        }
        Ok(s)
    }

    fn part1_forward_reference(input: &str) -> Result<String, String> {
        let puzzle = parse_input(input)?;
        let start_zero = usize::try_from(puzzle.password_start - 1)
            .map_err(|_| "Password start does not fit in usize".to_string())?;
        let end_zero = start_zero
            .checked_add(puzzle.password_length)
            .ok_or_else(|| "Password range overflows usize".to_string())?;
        let extended = extend_forward(puzzle.seed.as_bytes(), end_zero)?;
        let slice = &extended[start_zero..end_zero];
        Ok(slice.iter().map(|&b| b as char).collect())
    }

    #[test]
    fn example_matches_all_steps_and_password() {
        assert_eq!(part1(EXAMPLE), Ok("dceacbed".to_string()));
        assert_eq!(
            part1_forward_reference(EXAMPLE),
            Ok("dceacbed".to_string())
        );

        let expected_steps = [
            "abcdea",
            "abcdeacb",
            "abcdeacbedc",
            "abcdeacbedccaed",
            "abcdeacbedccaedebcae",
            "abcdeacbedccaedebcaecdebca",
            "abcdeacbedccaedebcaecdebcaaccdebc",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
        ];

        for expected in expected_steps {
            let forward = extend_forward(b"abcde", expected.len()).expect("valid forward step");
            assert_eq!(forward, expected.as_bytes());

            let mapped: Vec<u8> = (0..expected.len())
                .map(|i| char_at(b"abcde", i as u64).expect("valid mapped char"))
                .collect();
            assert_eq!(mapped, expected.as_bytes());
        }
    }

    #[test]
    fn handles_edge_cases_and_huge_start() {
        let inside_seed = "\
Seed: abcde
Password start: 2
Password length: 3";
        assert_eq!(part1(inside_seed), Ok("bcd".to_string()));
        assert_eq!(part1_forward_reference(inside_seed), Ok("bcd".to_string()));

        let straddling = "\
Seed: abcde
Password start: 4
Password length: 5";
        assert_eq!(part1(straddling), Ok("deacb".to_string()));
        assert_eq!(
            part1_forward_reference(straddling),
            Ok("deacb".to_string())
        );

        let single_char_valid = "\
Seed: z
Password start: 1
Password length: 2";
        assert_eq!(part1(single_char_valid), Ok("zz".to_string()));
        assert_eq!(
            part1_forward_reference(single_char_valid),
            Ok("zz".to_string())
        );

        let reordered_crlf = "\r\n\
            Password length: 8\r\n\
            \r\n\
            Password start: 60\r\n\
            Seed: abcde\r\n";
        assert_eq!(part1(reordered_crlf), Ok("dceacbed".to_string()));

        let huge_start = "\
Seed: vgbkdrqc
Password start: 1000000000000000000
Password length: 16";
        let huge_pw = part1(huge_start).expect("huge start solves quickly");
        assert_eq!(huge_pw.len(), 16);
        assert!(huge_pw.bytes().all(|b| b"vgbkdrqc".contains(&b)));
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(part1("").is_err());
        assert!(part1("   \r\n\t ").is_err());
        assert!(part1("Seed: abcde\nPassword start: 1").is_err());
        assert!(part1("Seed: abcde\nSeed: xyz\nPassword start: 1\nPassword length: 1").is_err());
        assert!(part1("Seed: abcde\nPassword start: 1\nPassword start: 2\nPassword length: 1").is_err());
        assert!(part1("Seed: abcde\nPassword start: 1\nPassword length: 1\nPassword length: 2").is_err());
        assert!(part1("Seed: abcde\nExtra: 1\nPassword start: 1\nPassword length: 1").is_err());
        assert!(part1("Seed: \nPassword start: 1\nPassword length: 1").is_err());
        assert!(part1("Seed: abc1\nPassword start: 1\nPassword length: 1").is_err());
        assert!(part1("Seed: a b\nPassword start: 1\nPassword length: 1").is_err());
        assert!(part1("Seed: abcde\nPassword start: 0\nPassword length: 1").is_err());
        assert!(part1("Seed: abcde\nPassword start: 1\nPassword length: 0").is_err());
        assert!(part1("Seed: abcde\nPassword start: foo\nPassword length: 1").is_err());
        assert!(part1("Seed: abcde\nPassword start: 1\nPassword length: bar").is_err());
        assert!(part1(&format!(
            "Seed: abcde\nPassword start: {}\nPassword length: 2",
            u64::MAX
        ))
        .is_err());
        assert!(part1("Seed: z\nPassword start: 1\nPassword length: 3").is_err());
        assert!(part1("Seed: z\nPassword start: 4\nPassword length: 1").is_err());
    }

    #[test]
    fn matches_independent_forward_reference() {
        for seed in [b"abcde".as_slice(), b"ab".as_slice(), b"vgbkdrqc".as_slice()] {
            let forward = extend_forward(seed, 2000).expect("valid forward simulation");
            for (idx, &expected) in forward.iter().enumerate() {
                assert_eq!(
                    char_at(seed, idx as u64),
                    Ok(expected),
                    "mismatch at index {idx} for seed {:?}",
                    std::str::from_utf8(seed)
                );
            }
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let solved = part1(&real_input).expect("valid puzzle input");
            let forward_ref = part1_forward_reference(&real_input).expect("valid forward ref");
            assert_eq!(solved, forward_ref);
        }
    }

    fn len_after_step(seed_len: u128, step: u128) -> u128 {
        seed_len + step * (step + 1) / 2
    }

    /// Independent Part 2 reference solver using exponential + binary search for step
    /// inversion down to a forward-simulated prefix of length 50,000 (no `isqrt`).
    fn char_at_bsearch_with_prefix(
        seed: &[u8],
        prefix: &[u8],
        index: u64,
    ) -> Result<u8, String> {
        if seed.is_empty() {
            return Err("Seed must not be empty".to_string());
        }
        let seed_len = seed.len() as u128;
        let prefix_len = prefix.len() as u64;
        let mut idx = index;

        while idx >= prefix_len {
            let idx128 = u128::from(idx);
            let mut lo = 1u128;
            let mut hi = 1u128;
            while len_after_step(seed_len, hi) <= idx128 {
                lo = hi + 1;
                hi *= 2;
            }
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if len_after_step(seed_len, mid) > idx128 {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
            let n = lo;
            let prev_len = len_after_step(seed_len, n - 1);
            let next_len = len_after_step(seed_len, n);
            assert!(prev_len <= idx128 && idx128 < next_len);
            if 2 * n - 1 > prev_len {
                return Err(format!(
                    "Step {n} requires {} characters, but string only has {prev_len}",
                    2 * n - 1
                ));
            }
            let offset = idx128 - prev_len;
            let source = (2 * n - 2) - offset;
            idx = u64::try_from(source)
                .map_err(|_| "Mapped source index overflows u64".to_string())?;
        }

        Ok(prefix[idx as usize])
    }

    fn part2_bsearch_reference(input: &str) -> Result<String, String> {
        let puzzle = parse_input(input)?;
        let start = puzzle
            .password_start
            .checked_add(PART2_START_OFFSET)
            .ok_or_else(|| "Part 2 password start overflows u64".to_string())?;
        let start_zero = start - 1;
        let len_u64 = u64::try_from(puzzle.password_length)
            .map_err(|_| "Password length does not fit in u64".to_string())?;
        start_zero
            .checked_add(len_u64)
            .ok_or_else(|| "Password range overflows u64".to_string())?;

        let prefix = extend_forward(puzzle.seed.as_bytes(), 50_000)?;
        let mut out = String::with_capacity(puzzle.password_length);
        for offset in 0..len_u64 {
            let ch = char_at_bsearch_with_prefix(
                puzzle.seed.as_bytes(),
                &prefix,
                start_zero + offset,
            )?;
            out.push(ch as char);
        }
        Ok(out)
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), Ok("edebcaac".to_string()));
        assert_eq!(part2_bsearch_reference(EXAMPLE), Ok("edebcaac".to_string()));
    }

    #[test]
    fn part2_handles_edge_cases_and_rejects_invalid() {
        assert!(part2("Seed: z\nPassword start: 1\nPassword length: 1").is_err());

        let start_overflow = format!(
            "Seed: abcde\nPassword start: {}\nPassword length: 1",
            u64::MAX - PART2_START_OFFSET + 1
        );
        assert!(part2(&start_overflow).is_err());

        let range_overflow = format!(
            "Seed: abcde\nPassword start: {}\nPassword length: 2",
            u64::MAX - PART2_START_OFFSET
        );
        assert!(part2(&range_overflow).is_err());

        let two_char_seed = "\
Seed: ab
Password start: 1
Password length: 12";
        assert_eq!(
            part2(two_char_seed),
            part2_bsearch_reference(two_char_seed)
        );
    }

    #[test]
    fn part2_matches_independent_reference() {
        let synthetic_two = "Seed: ab\nPassword start: 77\nPassword length: 16";
        assert_eq!(part2(synthetic_two), part2_bsearch_reference(synthetic_two));

        let synthetic_five = "Seed: xyzpq\nPassword start: 999999\nPassword length: 20";
        assert_eq!(part2(synthetic_five), part2_bsearch_reference(synthetic_five));

        assert_eq!(part2(EXAMPLE), part2_bsearch_reference(EXAMPLE));

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let solved = part2(&real_input).expect("valid puzzle input");
            let bsearch_ref =
                part2_bsearch_reference(&real_input).expect("valid Part 2 bsearch reference");
            assert_eq!(solved, bsearch_ref);
        }
    }
}
