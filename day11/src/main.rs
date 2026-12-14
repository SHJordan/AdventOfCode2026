use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const TARGET_ITEM_ID: i128 = 2026;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CmpOp {
    Lt,
    Gt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Condition {
    op: CmpOp,
    threshold: i128,
}

impl Condition {
    /// Returns `true` when `acc` satisfies this comparison condition.
    const fn matches(self, acc: i128) -> bool {
        match self.op {
            CmpOp::Lt => acc < self.threshold,
            CmpOp::Gt => acc > self.threshold,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i128),
    SubFrom(i128),
}

impl Op {
    /// Applies this arithmetic operation to `acc`, returning `None` on `i128` overflow.
    const fn apply(self, acc: i128) -> Option<i128> {
        match self {
            Self::Add(x) => acc.checked_add(x),
            Self::SubFrom(x) => x.checked_sub(acc),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Op,
    condition: Option<Condition>,
}

impl Instruction {
    /// Executes the instruction if its condition (if any) holds, returning `None` on overflow.
    const fn execute(self, acc: i128) -> Option<i128> {
        if let Some(cond) = self.condition
            && !cond.matches(acc)
        {
            return Some(acc);
        }
        self.op.apply(acc)
    }
}

/// Parses a condition clause of the form `acc < Y` or `acc > Y`.
fn parse_condition(text: &str, line_no: usize) -> Result<Condition, String> {
    let mut parts = text.split_ascii_whitespace();
    let (Some("acc"), Some(cmp), Some(val), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(format!(
            "Line {line_no}: expected 'acc < Y' or 'acc > Y', found '{text}'"
        ));
    };

    let op = match cmp {
        "<" => CmpOp::Lt,
        ">" => CmpOp::Gt,
        _ => {
            return Err(format!(
                "Line {line_no}: unsupported comparison operator '{cmp}'"
            ));
        }
    };

    let threshold = val.parse::<i128>().map_err(|err| {
        format!("Line {line_no}: invalid condition threshold '{val}': {err}")
    })?;

    Ok(Condition { op, threshold })
}

/// Parses an operation clause of the form `acc + X` or `X - acc`.
fn parse_op(text: &str, line_no: usize) -> Result<Op, String> {
    let mut parts = text.split_ascii_whitespace();
    let (Some(lhs), Some(operator), Some(rhs), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(format!(
            "Line {line_no}: expected 'acc + X' or 'X - acc', found '{text}'"
        ));
    };

    match (lhs, operator, rhs) {
        ("acc", "+", val) => {
            let x = val.parse::<i128>().map_err(|err| {
                format!("Line {line_no}: invalid integer '{val}' in addition: {err}")
            })?;
            Ok(Op::Add(x))
        }
        (val, "-", "acc") => {
            let x = val.parse::<i128>().map_err(|err| {
                format!("Line {line_no}: invalid integer '{val}' in subtraction: {err}")
            })?;
            Ok(Op::SubFrom(x))
        }
        _ => Err(format!("Line {line_no}: unsupported operation '{text}'")),
    }
}

/// Parses a single warehouse assembly instruction line.
fn parse_instruction(line: &str, line_no: usize) -> Result<Instruction, String> {
    let rest = line.strip_prefix("acc = ").ok_or_else(|| {
        format!("Line {line_no}: instruction must start with 'acc = ', found '{line}'")
    })?;

    let (op_text, cond_text) = match rest.split_once(" if ") {
        Some((op, cond)) => (op, Some(cond)),
        None => (rest, None),
    };

    let op = parse_op(op_text, line_no)?;
    let condition = match cond_text {
        Some(cond) => Some(parse_condition(cond, line_no)?),
        None => None,
    };

    Ok(Instruction { op, condition })
}

/// Parses all non-empty instruction lines from the puzzle input.
fn parse_instructions(input: &str) -> Result<Vec<Instruction>, String> {
    let mut instructions = Vec::new();
    for (zero_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        instructions.push(parse_instruction(line, zero_idx + 1)?);
    }

    if instructions.is_empty() {
        return Err("Puzzle input contains no instructions".to_string());
    }

    Ok(instructions)
}

/// Executes `instructions` from top to bottom starting with `initial_acc`.
fn execute_program(instructions: &[Instruction], initial_acc: i128) -> Result<i128, String> {
    let mut acc = initial_acc;
    for (idx, &instr) in instructions.iter().enumerate() {
        acc = instr.execute(acc).ok_or_else(|| {
            format!("Arithmetic overflow while executing instruction {}", idx + 1)
        })?;
    }
    Ok(acc)
}

/// Solves Day 11 Part 1 by running the logistics software on item `2026`.
fn part1(input: &str) -> Result<i128, String> {
    let instructions = parse_instructions(input)?;
    execute_program(&instructions, TARGET_ITEM_ID)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Bound {
    NegInf,
    Finite(i128),
    PosInf,
}

impl Bound {
    /// Shifts this bound by `offset`, returning `None` if a finite bound overflows `i128`.
    const fn checked_add_offset(self, offset: i128) -> Option<Self> {
        match self {
            Self::NegInf => Some(Self::NegInf),
            Self::Finite(v) => match v.checked_add(offset) {
                Some(sum) => Some(Self::Finite(sum)),
                None => None,
            },
            Self::PosInf => Some(Self::PosInf),
        }
    }

    /// Reflects this bound as `minuend - self`, reversing infinities and returning `None` on overflow.
    const fn checked_sub_from(self, minuend: i128) -> Option<Self> {
        match self {
            Self::NegInf => Some(Self::PosInf),
            Self::Finite(v) => match minuend.checked_sub(v) {
                Some(diff) => Some(Self::Finite(diff)),
                None => None,
            },
            Self::PosInf => Some(Self::NegInf),
        }
    }

    /// Returns `true` when `self` and `next` are adjacent finite integers (`self + 1 == next`).
    const fn is_immediately_before(self, next: Self) -> bool {
        match (self, next) {
            (Self::Finite(a), Self::Finite(b)) => matches!(a.checked_add(1), Some(sum) if sum == b),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Segment {
    lo: Bound,
    hi: Bound,
    count: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Delta {
    Sub(u128),
    Add(u128),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Event {
    pos: Bound,
    delta: Delta,
}

impl Event {
    /// Orders events by position, applying subtractions (`0`) before additions (`1`)
    /// at identical positions to avoid transient `u128` overflow.
    const fn sort_key(self) -> (Bound, u8) {
        let kind_rank = match self.delta {
            Delta::Sub(_) => 0,
            Delta::Add(_) => 1,
        };
        (self.pos, kind_rank)
    }
}

/// Applies `op` to an entire closed bound interval `[lo, hi]`, reversing endpoints on subtraction.
fn apply_op_to_bounds(lo: Bound, hi: Bound, op: Op) -> Result<(Bound, Bound), String> {
    match op {
        Op::Add(x) => {
            let new_lo = lo
                .checked_add_offset(x)
                .ok_or_else(|| "Bound overflow during addition".to_string())?;
            let new_hi = hi
                .checked_add_offset(x)
                .ok_or_else(|| "Bound overflow during addition".to_string())?;
            Ok((new_lo, new_hi))
        }
        Op::SubFrom(x) => {
            let new_lo = hi
                .checked_sub_from(x)
                .ok_or_else(|| "Bound overflow during subtraction".to_string())?;
            let new_hi = lo
                .checked_sub_from(x)
                .ok_or_else(|| "Bound overflow during subtraction".to_string())?;
            Ok((new_lo, new_hi))
        }
    }
}

/// Sums overlapping piecewise-constant segments via a sweep line and coalesces adjacent equal runs.
fn merge_pieces(pieces: &[Segment]) -> Result<Vec<Segment>, String> {
    if pieces.is_empty() {
        return Ok(Vec::new());
    }

    let mut events = Vec::with_capacity(pieces.len() * 2);
    for &piece in pieces {
        if piece.count == 0 || piece.lo > piece.hi {
            continue;
        }
        events.push(Event {
            pos: piece.lo,
            delta: Delta::Add(piece.count),
        });
        if let Bound::Finite(r) = piece.hi {
            let end_plus_one = r
                .checked_add(1)
                .ok_or_else(|| "Position overflow while closing segment".to_string())?;
            events.push(Event {
                pos: Bound::Finite(end_plus_one),
                delta: Delta::Sub(piece.count),
            });
        }
    }

    events.sort_unstable_by_key(|ev| ev.sort_key());

    let mut merged: Vec<Segment> = Vec::new();
    let mut cur: u128 = 0;
    let mut idx = 0;

    while idx < events.len() {
        let pos = events[idx].pos;
        while idx < events.len() && events[idx].pos == pos {
            match events[idx].delta {
                Delta::Sub(v) => {
                    cur = cur
                        .checked_sub(v)
                        .ok_or_else(|| "Multiplicity underflow during sweep".to_string())?;
                }
                Delta::Add(v) => {
                    cur = cur
                        .checked_add(v)
                        .ok_or_else(|| "Multiplicity overflow during sweep".to_string())?;
                }
            }
            idx += 1;
        }

        let hi = if idx < events.len() {
            match events[idx].pos {
                Bound::Finite(next_pos) => {
                    let end = next_pos
                        .checked_sub(1)
                        .ok_or_else(|| "Position underflow while closing segment".to_string())?;
                    Bound::Finite(end)
                }
                Bound::NegInf | Bound::PosInf => {
                    return Err("Unexpected non-finite event boundary during sweep".to_string());
                }
            }
        } else {
            Bound::PosInf
        };

        if cur > 0 && pos <= hi {
            if let Some(last) = merged.last_mut()
                && last.count == cur
                && last.hi.is_immediately_before(pos)
            {
                last.hi = hi;
            } else {
                merged.push(Segment {
                    lo: pos,
                    hi,
                    count: cur,
                });
            }
        }
    }

    Ok(merged)
}

/// Propagates the piecewise-constant multiplicity function across a single instruction.
fn step_segments(segments: &[Segment], instr: Instruction) -> Result<Vec<Segment>, String> {
    let mut pieces = Vec::with_capacity(segments.len() * 2);

    match instr.condition {
        None => {
            for &seg in segments {
                let (lo, hi) = apply_op_to_bounds(seg.lo, seg.hi, instr.op)?;
                pieces.push(Segment {
                    lo,
                    hi,
                    count: seg.count,
                });
            }
        }
        Some(Condition {
            op: CmpOp::Lt,
            threshold,
        }) => {
            let max_true = Bound::Finite(
                threshold
                    .checked_sub(1)
                    .ok_or_else(|| "Threshold underflow in '<' condition".to_string())?,
            );
            let min_false = Bound::Finite(threshold);

            for &seg in segments {
                let true_hi = seg.hi.min(max_true);
                if seg.lo <= true_hi {
                    let (lo, hi) = apply_op_to_bounds(seg.lo, true_hi, instr.op)?;
                    pieces.push(Segment {
                        lo,
                        hi,
                        count: seg.count,
                    });
                }

                let false_lo = seg.lo.max(min_false);
                if false_lo <= seg.hi {
                    pieces.push(Segment {
                        lo: false_lo,
                        hi: seg.hi,
                        count: seg.count,
                    });
                }
            }
        }
        Some(Condition {
            op: CmpOp::Gt,
            threshold,
        }) => {
            let min_true = Bound::Finite(
                threshold
                    .checked_add(1)
                    .ok_or_else(|| "Threshold overflow in '>' condition".to_string())?,
            );
            let max_false = Bound::Finite(threshold);

            for &seg in segments {
                let true_lo = seg.lo.max(min_true);
                if true_lo <= seg.hi {
                    let (lo, hi) = apply_op_to_bounds(true_lo, seg.hi, instr.op)?;
                    pieces.push(Segment {
                        lo,
                        hi,
                        count: seg.count,
                    });
                }

                let false_hi = seg.hi.min(max_false);
                if seg.lo <= false_hi {
                    pieces.push(Segment {
                        lo: seg.lo,
                        hi: false_hi,
                        count: seg.count,
                    });
                }
            }
        }
    }

    merge_pieces(&pieces)
}

/// Computes the exact piecewise-constant multiplicity function `m(y) = |{x in Z : F(x) = y}|`.
fn forward_multiplicity_segments(instructions: &[Instruction]) -> Result<Vec<Segment>, String> {
    let mut segments = vec![Segment {
        lo: Bound::NegInf,
        hi: Bound::PosInf,
        count: 1,
    }];

    for (idx, &instr) in instructions.iter().enumerate() {
        segments = step_segments(&segments, instr)
            .map_err(|err| format!("Instruction {}: {err}", idx + 1))?;
    }

    Ok(segments)
}

/// Looks up the multiplicity at `target` in a sorted, disjoint list of segments.
fn lookup_multiplicity(segments: &[Segment], target: i128) -> u128 {
    let key = Bound::Finite(target);
    let idx = segments.partition_point(|seg| seg.hi < key);
    match segments.get(idx) {
        Some(&seg) if seg.lo <= key && key <= seg.hi => seg.count,
        _ => 0,
    }
}

/// Counts how many integer initial accumulator values yield `target` after running `instructions`.
fn count_preimages(instructions: &[Instruction], target: i128) -> Result<u128, String> {
    let segments = forward_multiplicity_segments(instructions)?;
    Ok(lookup_multiplicity(&segments, target))
}

/// Solves Day 11 Part 2 by counting all integer location IDs that produce item `2026`.
fn part2(input: &str) -> Result<u128, String> {
    let instructions = parse_instructions(input)?;
    count_preimages(&instructions, TARGET_ITEM_ID)
}

/// Resolves `day11/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day11/`.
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    /// Independent reference evaluator implemented directly via string splitting
    /// without sharing parser or AST code with the production solver.
    fn reference_eval(input: &str, initial_acc: i128) -> i128 {
        let mut acc = initial_acc;
        for raw_line in input.lines() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            let tokens: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(tokens[0], "acc");
            assert_eq!(tokens[1], "=");

            let should_run = match tokens.len() {
                5 => true,
                9 => {
                    assert_eq!(tokens[5], "if");
                    assert_eq!(tokens[6], "acc");
                    let threshold: i128 = tokens[8].parse().expect("valid reference threshold");
                    match tokens[7] {
                        "<" => acc < threshold,
                        ">" => acc > threshold,
                        other => panic!("unexpected comparator '{other}'"),
                    }
                }
                len => panic!("unexpected token count {len} in line '{line}'"),
            };

            if should_run {
                acc = match (tokens[2], tokens[3], tokens[4]) {
                    ("acc", "+", x_str) => {
                        let x: i128 = x_str.parse().expect("valid reference addend");
                        acc + x
                    }
                    (x_str, "-", "acc") => {
                        let x: i128 = x_str.parse().expect("valid reference minuend");
                        x - acc
                    }
                    other => panic!("unexpected op tokens {other:?}"),
                };
            }
        }
        acc
    }

    #[test]
    fn micro_examples_match_statement() {
        let seq1 = parse_instructions("acc = acc + -3\nacc = 93 - acc").unwrap();
        let after_first = seq1[0].execute(11).unwrap();
        assert_eq!(after_first, 8);
        let after_second = seq1[1].execute(after_first).unwrap();
        assert_eq!(after_second, 85);

        let seq2 =
            parse_instructions("acc = acc + 10 if acc < 100\nacc = acc + 10 if acc < 100")
                .unwrap();
        let once = seq2[0].execute(90).unwrap();
        assert_eq!(once, 100);
        let twice = seq2[1].execute(once).unwrap();
        assert_eq!(twice, 100);
    }

    #[test]
    fn example_matches_expected_location_id() {
        assert_eq!(part1(EXAMPLE), Ok(3545));
    }

    #[test]
    fn boundary_and_formatting_edge_cases() {
        // Strict inequality: equality does not trigger `<` or `>`.
        let eq_prog = "\r\n  acc = acc + 50 if acc < 2026\r\n\r\n  acc = 0 - acc if acc > 2026\r\n";
        assert_eq!(part1(eq_prog), Ok(2026));

        // Negative operands and SubFrom with negative constant.
        let neg_prog = "acc = acc + -2050\nacc = -100 - acc\n";
        // 2026 + (-2050) = -24; -100 - (-24) = -76
        assert_eq!(part1(neg_prog), Ok(-76));
    }

    #[test]
    fn rejects_empty_and_invalid_inputs() {
        assert!(part1("").is_err());
        assert!(part1("   \n\t\r\n  ").is_err());

        for bad in [
            "acc + 1",
            "x = acc + 1",
            "acc = acc * 2",
            "acc = acc - 5",
            "acc = 5 + acc",
            "acc = acc + 1 if acc <= 10",
            "acc = acc + 1 if foo < 10",
            "acc = acc + 1 if acc < 10 if acc > 0",
            "acc = acc + notanumber",
            "acc = acc + 1 if acc < nope",
        ] {
            assert!(
                part1(bad).is_err(),
                "expected error for invalid line '{bad}'"
            );
        }
    }

    #[test]
    fn detects_arithmetic_overflow() {
        let max_add = parse_instructions("acc = acc + 1").unwrap();
        assert!(execute_program(&max_add, i128::MAX).is_err());

        let min_add = parse_instructions("acc = acc + -1").unwrap();
        assert!(execute_program(&min_add, i128::MIN).is_err());

        let sub_overflow = parse_instructions("acc = -10 - acc").unwrap();
        assert!(execute_program(&sub_overflow, i128::MAX).is_err());
    }

    #[test]
    fn matches_independent_reference_evaluator() {
        assert_eq!(part1(EXAMPLE).unwrap(), reference_eval(EXAMPLE, TARGET_ITEM_ID));

        let large_program = "\
acc = acc + 1864688890
acc = 23122812360102 - acc if acc < 11603822685287
acc = -52499068695024 - acc if acc > -26393971484583
acc = -14578244713846 - acc
acc = acc + 762513762704 if acc > -11936830312002
acc = acc + -993";
        assert_eq!(
            part1(large_program).unwrap(),
            reference_eval(large_program, TARGET_ITEM_ID)
        );

        if let Ok(raw) = fs::read_to_string(default_input_path()) {
            assert_eq!(
                part1(&raw).unwrap(),
                reference_eval(&raw, TARGET_ITEM_ID)
            );
        }
    }

    /// Independent backward-interval solver computing closed preimage intervals `[lo, hi]`
    /// directly by inverting instructions from last to first.
    fn backward_preimage_intervals(instructions: &[Instruction], target: i128) -> Vec<[i128; 2]> {
        let mut intervals = vec![[target, target]];

        for &instr in instructions.iter().rev() {
            let mut next = Vec::with_capacity(intervals.len() * 2);
            for [l, r] in intervals {
                match instr.condition {
                    None => {
                        let [nl, nr] = match instr.op {
                            Op::Add(x) => [l - x, r - x],
                            Op::SubFrom(x) => [x - r, x - l],
                        };
                        next.push([nl, nr]);
                    }
                    Some(Condition {
                        op: CmpOp::Lt,
                        threshold,
                    }) => {
                        let fl = l.max(threshold);
                        if fl <= r {
                            next.push([fl, r]);
                        }
                        let [tl, tr] = match instr.op {
                            Op::Add(x) => [l - x, r - x],
                            Op::SubFrom(x) => [x - r, x - l],
                        };
                        let cr = tr.min(threshold - 1);
                        if tl <= cr {
                            next.push([tl, cr]);
                        }
                    }
                    Some(Condition {
                        op: CmpOp::Gt,
                        threshold,
                    }) => {
                        let fr = r.min(threshold);
                        if l <= fr {
                            next.push([l, fr]);
                        }
                        let [tl, tr] = match instr.op {
                            Op::Add(x) => [l - x, r - x],
                            Op::SubFrom(x) => [x - r, x - l],
                        };
                        let cl = tl.max(threshold + 1);
                        if cl <= tr {
                            next.push([cl, tr]);
                        }
                    }
                }
            }

            next.sort_unstable();
            let mut merged: Vec<[i128; 2]> = Vec::new();
            for [l, r] in next {
                if let Some(last) = merged.last_mut()
                    && l <= last[1] + 1
                {
                    last[1] = last[1].max(r);
                } else {
                    merged.push([l, r]);
                }
            }
            intervals = merged;
        }

        intervals
    }

    #[test]
    fn example_part2_matches_statement() {
        let expected_ids = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        assert_eq!(part2(EXAMPLE), Ok(expected_ids.len() as u128));

        let instructions = parse_instructions(EXAMPLE).unwrap();
        let brute_force_ids: Vec<i128> = (-5_000..=5_000)
            .filter(|&loc| execute_program(&instructions, loc).unwrap() == TARGET_ITEM_ID)
            .collect();
        assert_eq!(brute_force_ids, expected_ids);
    }

    #[test]
    fn part2_edge_cases_and_negative_locations() {
        // Unreachable target: `acc = 100 - acc if acc > 50` maps all values to <= 50.
        assert_eq!(part2("acc = 100 - acc if acc > 50"), Ok(0));

        // Unconditional program is a bijection on Z, so every target has multiplicity 1.
        assert_eq!(
            part2("acc = acc + 10\nacc = 500 - acc\nacc = acc + -7"),
            Ok(1)
        );

        // Negative location IDs are valid preimages.
        let neg_shift = parse_instructions("acc = acc + 2500").unwrap();
        assert_eq!(count_preimages(&neg_shift, TARGET_ITEM_ID), Ok(1));
        assert_eq!(execute_program(&neg_shift, -474), Ok(TARGET_ITEM_ID));

        // Conditional reflection producing both negative and positive preimages.
        let two_preimages = parse_instructions("acc = -1000 - acc if acc < -500").unwrap();
        let segments = forward_multiplicity_segments(&two_preimages).unwrap();
        let brute_matches: Vec<i128> = (-5_000..=5_000)
            .filter(|&loc| execute_program(&two_preimages, loc).unwrap() == 100)
            .collect();
        assert_eq!(brute_matches, vec![-1100, 100]);
        assert_eq!(lookup_multiplicity(&segments, 100), 2);

        // Threshold equality boundary: acc == Y takes the false branch.
        let eq_prog = parse_instructions("acc = acc + 10 if acc < 10\nacc = acc + 5 if acc > 10").unwrap();
        let eq_segs = forward_multiplicity_segments(&eq_prog).unwrap();
        for target in -30..=40 {
            let brute = (-100..=100)
                .filter(|&loc| execute_program(&eq_prog, loc).unwrap() == target)
                .count() as u128;
            assert_eq!(lookup_multiplicity(&eq_segs, target), brute, "target={target}");
        }

        // Synthetic multi-branch program verified across a wide target window against brute-force.
        let synthetic = parse_instructions(
            "\
acc = acc + 30 if acc < 10
acc = 25 - acc
acc = -10 - acc if acc < -5
acc = acc + -12 if acc > 4
acc = 8 - acc",
        )
        .unwrap();
        let syn_segs = forward_multiplicity_segments(&synthetic).unwrap();
        for target in -80..=80 {
            let brute = (-500..=500)
                .filter(|&loc| execute_program(&synthetic, loc).unwrap() == target)
                .count() as u128;
            assert_eq!(lookup_multiplicity(&syn_segs, target), brute, "target={target}");
        }

        // Overflow and underflow detection in Part 2.
        assert!(part2("acc = acc + 1 if acc < -170141183460469231731687303715884105728").is_err());
        assert!(part2("acc = acc + 170141183460469231731687303715884105727 if acc > 0").is_err());
    }

    #[test]
    fn part2_matches_independent_backward_and_meet_in_the_middle_reference() {
        let example_instrs = parse_instructions(EXAMPLE).unwrap();
        let example_intervals = backward_preimage_intervals(&example_instrs, TARGET_ITEM_ID);
        let expanded: Vec<i128> = example_intervals
            .iter()
            .flat_map(|&[lo, hi]| lo..=hi)
            .collect();
        assert_eq!(expanded.len() as u128, part2(EXAMPLE).unwrap());
        assert_eq!(
            expanded,
            vec![
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507
            ]
        );

        if let Ok(raw) = fs::read_to_string(default_input_path()) {
            let instructions = parse_instructions(&raw).unwrap();
            let full = part2(&raw).unwrap();
            let full_segments = forward_multiplicity_segments(&instructions).unwrap();
            assert!(full_segments.len() <= 2 * instructions.len() + 1);

            for split in [40usize, 50, 70] {
                let fwd = forward_multiplicity_segments(&instructions[..split]).unwrap();
                let bwd = backward_preimage_intervals(&instructions[split..], TARGET_ITEM_ID);

                let mut total: u128 = 0;
                for [bl, br] in bwd {
                    let b_lo = Bound::Finite(bl);
                    let b_hi = Bound::Finite(br);
                    for seg in &fwd {
                        let lo = b_lo.max(seg.lo);
                        let hi = b_hi.min(seg.hi);
                        if let (Bound::Finite(a), Bound::Finite(b)) = (lo, hi)
                            && a <= b
                        {
                            let width = u128::try_from(b - a + 1).unwrap();
                            total += width * seg.count;
                        }
                    }
                }
                assert_eq!(total, full, "meet-in-the-middle mismatch at split={split}");
            }
        }
    }
}
