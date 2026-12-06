use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const MAX_PRESSES_PART1: usize = 3;
const MAX_DISPLAY_PART2: usize = 9_999;

/// Returns `true` when `raw` consists of one or more ASCII decimal digits.
fn is_ascii_digits(raw: &str) -> bool {
    !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit())
}

/// Parses a non-empty ASCII decimal digit string into `u128`.
fn parse_digits_u128(raw: &str, context: &str) -> Result<u128, String> {
    if !is_ascii_digits(raw) {
        return Err(format!("Invalid digits '{raw}' in {context}"));
    }

    raw.parse::<u128>()
        .map_err(|_| format!("Value '{raw}' in {context} overflowed u128"))
}

/// A button on the Elves' fancy microwave.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    /// `[A]`: Appends digits `A` to the displayed value (replaces `0`).
    Append { value: u128, multiplier: u128 },
    /// `[*A]`: Multiplies the displayed value by `A`.
    Multiply(u128),
    /// `[/A]`: Divides the displayed value by `A`, rounding down.
    Divide(u128),
    /// `[A->B]`: Replaces all occurrences of substring `A` with `B` in decimal digits.
    Replace { from: String, to: String },
    /// `[oct]`: Replaces the displayed value with its octal representation read as base-10.
    Octal,
    /// `[bksp]`: Drops the rightmost digit (or turns a single digit into `0`).
    Backspace,
}

impl Button {
    /// Parses a single bracketed button token such as `[9]`, `[*9]`, `[/3]`, `[1->9]`, `[oct]`, or `[bksp]`.
    fn parse(token: &str) -> Result<Self, String> {
        let inner = token
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| format!("Invalid button token '{token}': expected '[...]'"))?;

        if inner.is_empty() {
            return Err("Button token '[]' cannot be empty".to_string());
        }

        match inner {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ => {
                if let Some(rest) = inner.strip_prefix('*') {
                    let factor = parse_digits_u128(rest, "multiply button")?;
                    Ok(Self::Multiply(factor))
                } else if let Some(rest) = inner.strip_prefix('/') {
                    let divisor = parse_digits_u128(rest, "divide button")?;
                    if divisor == 0 {
                        return Err("Divide button cannot divide by zero".to_string());
                    }
                    Ok(Self::Divide(divisor))
                } else if let Some((from, to)) = inner.split_once("->") {
                    if !is_ascii_digits(from) || !is_ascii_digits(to) {
                        return Err(format!(
                            "Invalid replacement button '[{inner}]': both sides must be ASCII digits"
                        ));
                    }
                    Ok(Self::Replace {
                        from: from.to_string(),
                        to: to.to_string(),
                    })
                } else if is_ascii_digits(inner) {
                    let value = parse_digits_u128(inner, "append button")?;
                    let digits = u32::try_from(inner.len())
                        .map_err(|_| format!("Append button '[{inner}]' is too long"))?;
                    let multiplier = 10_u128
                        .checked_pow(digits)
                        .ok_or_else(|| format!("Append button '[{inner}]' overflowed u128"))?;
                    Ok(Self::Append { value, multiplier })
                } else {
                    Err(format!("Unsupported button token '[{inner}]'"))
                }
            }
        }
    }

    /// Applies this button press to `display`, returning `None` if the result overflows `u128`.
    fn apply_checked(&self, display: u128) -> Option<u128> {
        match self {
            Self::Append { value, multiplier } => {
                if display == 0 {
                    Some(*value)
                } else {
                    display
                        .checked_mul(*multiplier)
                        .and_then(|shifted| shifted.checked_add(*value))
                }
            }
            Self::Multiply(factor) => display.checked_mul(*factor),
            Self::Divide(divisor) => Some(display / *divisor),
            Self::Replace { from, to } => display.to_string().replace(from, to).parse::<u128>().ok(),
            Self::Octal => {
                let mut n = display;
                let mut result = 0_u128;
                let mut place = 1_u128;
                while n > 0 {
                    let digit = n % 8;
                    n /= 8;
                    let term = digit.checked_mul(place)?;
                    result = result.checked_add(term)?;
                    if n > 0 {
                        place = place.checked_mul(10)?;
                    }
                }
                Some(result)
            }
            Self::Backspace => Some(display / 10),
        }
    }

    /// Applies this button press to `display` and returns the resulting display value.
    fn apply(&self, display: u128) -> Result<u128, String> {
        self.apply_checked(display)
            .ok_or_else(|| format!("Button {self:?} overflowed u128 for display {display}"))
    }

    /// Applies this button press subject to `max_display`; results exceeding the cap have no effect.
    fn apply_bounded(&self, display: u128, max_display: u128) -> u128 {
        self.apply_checked(display)
            .filter(|&next| next <= max_display)
            .unwrap_or(display)
    }
}

/// Parses all whitespace-separated button tokens from the puzzle input.
fn parse_buttons(input: &str) -> Result<Vec<Button>, String> {
    input.split_whitespace().map(Button::parse).collect()
}

/// Returns every distinct display value reachable from `0` in at most `max_presses` presses.
fn reachable_values(buttons: &[Button], max_presses: usize) -> Result<HashSet<u128>, String> {
    let mut seen = HashSet::from([0_u128]);
    let mut frontier = vec![0_u128];

    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }
        let mut next_frontier = Vec::new();
        for &display in &frontier {
            for button in buttons {
                let next = button.apply(display)?;
                if seen.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    Ok(seen)
}

/// Returns a bitmap of all values in `0..=max_display` reachable from `0` in any number of presses.
fn reachable_bounded(buttons: &[Button], max_display: usize) -> Vec<bool> {
    let mut visited = vec![false; max_display + 1];
    visited[0] = true;
    let mut queue = VecDeque::from([0_usize]);
    let cap = max_display as u128;

    while let Some(display) = queue.pop_front() {
        for button in buttons {
            let next = button.apply_bounded(display as u128, cap) as usize;
            if !visited[next] {
                visited[next] = true;
                queue.push_back(next);
            }
        }
    }

    visited
}

/// Solves Day 5 Part 1 by summing all distinct values reachable in at most 3 button presses.
fn part1(input: &str) -> Result<u128, String> {
    let buttons = parse_buttons(input)?;
    let reachable = reachable_values(&buttons, MAX_PRESSES_PART1)?;
    reachable.into_iter().try_fold(0_u128, |acc, value| {
        acc.checked_add(value)
            .ok_or_else(|| "Sum of reachable values overflowed u128".to_string())
    })
}

/// Solves Day 5 Part 2 by summing all distinct 4-digit-capped values reachable in any number of presses.
fn part2(input: &str) -> Result<u128, String> {
    let buttons = parse_buttons(input)?;
    let visited = reachable_bounded(&buttons, MAX_DISPLAY_PART2);
    let sum = visited
        .iter()
        .enumerate()
        .filter_map(|(value, &seen)| seen.then_some(value as u128))
        .sum();
    Ok(sum)
}

/// Resolves `day05/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day05/`.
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
    use std::collections::BTreeSet;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    const PUZZLE_INPUT: &str = "[oct] [1->9] [*9] [*5] [/3] [6] [bksp] [9] [0->2]";

    fn apply_string_reference(token: &str, display: u128) -> u128 {
        let inner = token
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .expect("valid token");

        if inner == "oct" {
            return format!("{display:o}").parse::<u128>().expect("valid octal");
        }
        if inner == "bksp" {
            let mut s = display.to_string();
            s.pop();
            return if s.is_empty() {
                0
            } else {
                s.parse::<u128>().expect("valid digits")
            };
        }
        if let Some(rest) = inner.strip_prefix('*') {
            return display * rest.parse::<u128>().expect("valid factor");
        }
        if let Some(rest) = inner.strip_prefix('/') {
            return display / rest.parse::<u128>().expect("valid divisor");
        }
        if let Some((from, to)) = inner.split_once("->") {
            return display
                .to_string()
                .replace(from, to)
                .parse::<u128>()
                .expect("valid replaced digits");
        }

        if display == 0 {
            inner.parse::<u128>().expect("valid append")
        } else {
            format!("{display}{inner}")
                .parse::<u128>()
                .expect("valid appended digits")
        }
    }

    fn exhaustive_reachable(input: &str, max_presses: usize) -> BTreeSet<u128> {
        fn dfs(
            tokens: &[&str],
            current: u128,
            remaining: usize,
            out: &mut BTreeSet<u128>,
        ) {
            out.insert(current);
            if remaining == 0 {
                return;
            }
            for &token in tokens {
                let next = apply_string_reference(token, current);
                dfs(tokens, next, remaining - 1, out);
            }
        }

        let tokens: Vec<&str> = input.split_whitespace().collect();
        let mut out = BTreeSet::new();
        dfs(&tokens, 0, max_presses, &mut out);
        out
    }

    #[test]
    fn part1_matches_example() {
        let buttons = parse_buttons(EXAMPLE).expect("valid example buttons");
        let mut sorted: Vec<u128> = reachable_values(&buttons, 3)
            .expect("reachable values")
            .into_iter()
            .collect();
        sorted.sort_unstable();

        assert_eq!(
            sorted,
            vec![
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999,
            ]
        );
        assert_eq!(part1(EXAMPLE), Ok(4268));
    }

    #[test]
    fn button_operations_match_spec_examples() {
        let append_3 = Button::parse("[3]").unwrap();
        assert_eq!(append_3.apply(0), Ok(3));
        assert_eq!(append_3.apply(3), Ok(33));

        let mul_11 = Button::parse("[*11]").unwrap();
        assert_eq!(mul_11.apply(0), Ok(0));
        assert_eq!(mul_11.apply(123), Ok(1353));

        let div_7 = Button::parse("[/7]").unwrap();
        assert_eq!(div_7.apply(118), Ok(16));
        assert_eq!(div_7.apply(16), Ok(2));

        let rep_1_to_8 = Button::parse("[1->8]").unwrap();
        assert_eq!(rep_1_to_8.apply(101), Ok(808));

        let rep_0_to_8 = Button::parse("[0->8]").unwrap();
        assert_eq!(rep_0_to_8.apply(0), Ok(8));

        let oct = Button::parse("[oct]").unwrap();
        assert_eq!(oct.apply(0), Ok(0));
        assert_eq!(oct.apply(123), Ok(173));
        assert_eq!(oct.apply(173), Ok(255));

        let bksp = Button::parse("[bksp]").unwrap();
        assert_eq!(bksp.apply(26), Ok(2));
        assert_eq!(bksp.apply(2), Ok(0));
        assert_eq!(bksp.apply(0), Ok(0));
    }

    #[test]
    fn handles_edge_cases_and_invalid_inputs() {
        let rep_1_to_0 = Button::parse("[1->0]").unwrap();
        assert_eq!(rep_1_to_0.apply(101), Ok(0));
        assert_eq!(rep_1_to_0.apply(105), Ok(5));

        let append_0 = Button::parse("[0]").unwrap();
        assert_eq!(append_0.apply(0), Ok(0));
        assert_eq!(append_0.apply(5), Ok(50));

        let append_12 = Button::parse("[12]").unwrap();
        assert_eq!(append_12.apply(0), Ok(12));
        assert_eq!(append_12.apply(3), Ok(312));

        let rep_12_to_34 = Button::parse("[12->34]").unwrap();
        assert_eq!(rep_12_to_34.apply(11212), Ok(13434));

        assert_eq!(part1(""), Ok(0));
        assert_eq!(part1("   \r\n  \t "), Ok(0));

        assert!(Button::parse("[/0]").is_err());
        assert!(Button::parse("[+5]").is_err());
        assert!(Button::parse("[*+5]").is_err());
        assert!(Button::parse("9").is_err());
        assert!(Button::parse("[]").is_err());
        assert!(Button::parse("[hex]").is_err());
        assert!(Button::parse("[1->2->3]").is_err());
    }

    #[test]
    fn bfs_matches_exhaustive_enumeration() {
        for input in [EXAMPLE, PUZZLE_INPUT] {
            let buttons = parse_buttons(input).expect("valid buttons");
            let bfs_set: BTreeSet<u128> = reachable_values(&buttons, 3)
                .expect("reachable values")
                .into_iter()
                .collect();
            let ref_set = exhaustive_reachable(input, 3);
            assert_eq!(bfs_set, ref_set, "mismatch for input: {input}");
        }
    }

    #[test]
    fn part2_matches_example() {
        let buttons = parse_buttons(EXAMPLE).expect("valid example buttons");
        let visited = reachable_bounded(&buttons, MAX_DISPLAY_PART2);
        let count = visited.iter().filter(|&&seen| seen).count();
        assert_eq!(count, 8040);
        assert_eq!(part2(EXAMPLE), Ok(35_332_647));
    }

    #[test]
    fn bounded_apply_matches_spec_and_edges() {
        let cap = MAX_DISPLAY_PART2 as u128;

        let mul_2 = Button::parse("[*2]").unwrap();
        assert_eq!(mul_2.apply_bounded(4096, cap), 8192);
        assert_eq!(mul_2.apply_bounded(8192, cap), 8192);

        let oct = Button::parse("[oct]").unwrap();
        assert_eq!(oct.apply_bounded(4095, cap), 7777);
        assert_eq!(oct.apply_bounded(4096, cap), 4096);

        let append_9 = Button::parse("[9]").unwrap();
        assert_eq!(append_9.apply_bounded(999, cap), 9999);
        assert_eq!(append_9.apply_bounded(1000, cap), 1000);

        let rep_1_to_99 = Button::parse("[1->99]").unwrap();
        assert_eq!(rep_1_to_99.apply_bounded(12, cap), 992);
        assert_eq!(rep_1_to_99.apply_bounded(100, cap), 9900);
        assert_eq!(rep_1_to_99.apply_bounded(1000, cap), 1000);

        let append_12345 = Button::parse("[12345]").unwrap();
        assert_eq!(append_12345.apply_bounded(0, cap), 0);

        let huge_mul = Button::parse("[*99999999999999999999999999999999999999]").unwrap();
        assert_eq!(huge_mul.apply_bounded(9999, cap), 9999);
    }

    #[test]
    fn part2_handles_edge_cases() {
        assert_eq!(part2(""), Ok(0));
        assert_eq!(part2("   \r\n  \t "), Ok(0));
        assert_eq!(part2("[1]"), Ok(1234));
        assert_eq!(part2("[*2]"), Ok(0));
    }

    #[test]
    fn part2_matches_string_reference() {
        let cap = MAX_DISPLAY_PART2 as u128;
        for input in [EXAMPLE, PUZZLE_INPUT] {
            let tokens: Vec<&str> = input.split_whitespace().collect();
            let mut ref_set = BTreeSet::from([0_u128]);
            let mut queue = VecDeque::from([0_u128]);
            while let Some(display) = queue.pop_front() {
                for &token in &tokens {
                    let candidate = apply_string_reference(token, display);
                    let next = if candidate <= cap { candidate } else { display };
                    if ref_set.insert(next) {
                        queue.push_back(next);
                    }
                }
            }

            let buttons = parse_buttons(input).expect("valid buttons");
            let visited = reachable_bounded(&buttons, MAX_DISPLAY_PART2);
            let bfs_set: BTreeSet<u128> = visited
                .iter()
                .enumerate()
                .filter_map(|(value, &seen)| seen.then_some(value as u128))
                .collect();

            assert_eq!(bfs_set, ref_set, "mismatch for input: {input}");
        }
    }
}
