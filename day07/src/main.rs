use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PART1_TARGET: &str = "SHOVEL";
const PART2_TARGET: &str = "X";

type Point = (i64, i64);

/// Parsed coordinate rule from the Elf's location instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    At {
        target: String,
        pos: Point,
    },
    Offset {
        target: String,
        dx: i64,
        dy: i64,
        base: String,
    },
    Between {
        target: String,
        first: String,
        second: String,
    },
}

/// Exact reduced rational number (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rat {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn from_i64(value: i64) -> Self {
        Self {
            num: value as i128,
            den: 1,
        }
    }

    fn new(num: i128, den: i128) -> Result<Self, String> {
        if den == 0 {
            return Err("Division by zero in rational arithmetic".to_string());
        }
        if num == 0 {
            return Ok(Self::ZERO);
        }
        let (num, den) = if den < 0 {
            (
                num.checked_neg()
                    .ok_or_else(|| "Rational numerator overflowed i128".to_string())?,
                den.checked_neg()
                    .ok_or_else(|| "Rational denominator overflowed i128".to_string())?,
            )
        } else {
            (num, den)
        };
        let g = gcd_u128(num.unsigned_abs(), den.unsigned_abs()) as i128;
        Ok(Self {
            num: num / g,
            den: den / g,
        })
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn add_or_sub(self, rhs: Self, add: bool) -> Result<Self, String> {
        let g = gcd_u128(self.den.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let d1 = self.den / g;
        let d2 = rhs.den / g;
        let left = self
            .num
            .checked_mul(d2)
            .ok_or_else(|| "Rational arithmetic overflowed i128".to_string())?;
        let right = rhs
            .num
            .checked_mul(d1)
            .ok_or_else(|| "Rational arithmetic overflowed i128".to_string())?;
        let num = if add {
            left.checked_add(right)
        } else {
            left.checked_sub(right)
        }
        .ok_or_else(|| "Rational arithmetic overflowed i128".to_string())?;
        let den = self
            .den
            .checked_mul(d2)
            .ok_or_else(|| "Rational denominator overflowed i128".to_string())?;
        Self::new(num, den)
    }

    fn checked_sub(self, rhs: Self) -> Result<Self, String> {
        self.add_or_sub(rhs, false)
    }

    fn checked_mul(self, rhs: Self) -> Result<Self, String> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::ZERO);
        }
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den.unsigned_abs()) as i128;
        let num = (self.num / g1)
            .checked_mul(rhs.num / g2)
            .ok_or_else(|| "Rational multiplication overflowed i128".to_string())?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| "Rational denominator overflowed i128".to_string())?;
        Ok(Self { num, den })
    }

    fn checked_div(self, rhs: Self) -> Result<Self, String> {
        if rhs.is_zero() {
            return Err("Division by zero in rational arithmetic".to_string());
        }
        let inv = Self::new(rhs.den, rhs.num)?;
        self.checked_mul(inv)
    }

    fn to_exact_i64(self, context: &str) -> Result<i64, String> {
        if self.den != 1 {
            return Err(format!(
                "{context}: expected integer coordinate, got {}/{}",
                self.num, self.den
            ));
        }
        i64::try_from(self.num).map_err(|_| format!("{context}: coordinate overflowed i64"))
    }
}

/// Validates that a location name is a non-empty string of ASCII uppercase letters.
fn validate_location_name(name: &str, line_no: usize) -> Result<(), String> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(format!("Line {line_no}: invalid location name '{name}'"));
    }
    Ok(())
}

/// Parses a signed decimal integer token, optionally requiring an explicit `+` or `-` sign.
fn parse_signed_coord(raw: &str, require_sign: bool, line_no: usize) -> Result<i64, String> {
    let digits = if let Some(rest) = raw.strip_prefix(['+', '-']) {
        rest
    } else if require_sign {
        return Err(format!(
            "Line {line_no}: expected explicit '+' or '-' sign in offset '{raw}'"
        ));
    } else {
        raw
    };

    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Line {line_no}: invalid integer coordinate '{raw}'"));
    }

    raw.parse::<i64>()
        .map_err(|_| format!("Line {line_no}: coordinate '{raw}' overflowed i64"))
}

/// Parses an `"x,y"` coordinate pair.
fn parse_point(raw: &str, require_sign: bool, line_no: usize) -> Result<Point, String> {
    let (raw_x, raw_y) = raw
        .split_once(',')
        .ok_or_else(|| format!("Line {line_no}: expected 'x,y' coordinates in '{raw}'"))?;
    let x = parse_signed_coord(raw_x, require_sign, line_no)?;
    let y = parse_signed_coord(raw_y, require_sign, line_no)?;
    Ok((x, y))
}

/// Parses all non-empty lines into location instructions.
fn parse_instructions(input: &str) -> Result<Vec<Instruction>, String> {
    let mut instructions = Vec::new();

    for (line_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = line_idx + 1;

        let (target, rhs) = line
            .split_once(" is ")
            .ok_or_else(|| format!("Line {line_no}: expected '<LOC> is ...' in '{line}'"))?;
        validate_location_name(target, line_no)?;

        if let Some(coords) = rhs.strip_prefix("at ") {
            let pos = parse_point(coords, false, line_no)?;
            instructions.push(Instruction::At {
                target: target.to_string(),
                pos,
            });
        } else if let Some(pair) = rhs.strip_prefix("between ") {
            let (first, second) = pair.split_once(" and ").ok_or_else(|| {
                format!("Line {line_no}: expected 'between <A> and <B>' in '{line}'")
            })?;
            validate_location_name(first, line_no)?;
            validate_location_name(second, line_no)?;
            instructions.push(Instruction::Between {
                target: target.to_string(),
                first: first.to_string(),
                second: second.to_string(),
            });
        } else if let Some((offset, base)) = rhs.split_once(" from ") {
            let (dx, dy) = parse_point(offset, true, line_no)?;
            validate_location_name(base, line_no)?;
            instructions.push(Instruction::Offset {
                target: target.to_string(),
                dx,
                dy,
                base: base.to_string(),
            });
        } else {
            return Err(format!("Line {line_no}: unrecognized instruction '{line}'"));
        }
    }

    if instructions.is_empty() {
        return Err("Input does not contain any instructions".to_string());
    }

    Ok(instructions)
}

#[derive(Debug, Clone, Copy)]
enum IndexedEq {
    At {
        target: usize,
        pos: Point,
    },
    Offset {
        target: usize,
        dx: i64,
        dy: i64,
        base: usize,
    },
    Between {
        target: usize,
        first: usize,
        second: usize,
    },
}

fn intern_name<'a>(
    name: &'a str,
    name_to_id: &mut HashMap<&'a str, usize>,
    id_to_name: &mut Vec<&'a str>,
) -> usize {
    if let Some(&id) = name_to_id.get(name) {
        id
    } else {
        let id = id_to_name.len();
        id_to_name.push(name);
        name_to_id.insert(name, id);
        id
    }
}

/// Indexes instructions into integer variable IDs and collects the undirected
/// connected component containing `target`.
fn build_target_component<'a>(
    instructions: &'a [Instruction],
    target: &str,
) -> Result<(usize, Vec<IndexedEq>, Vec<bool>), String> {
    let mut name_to_id: HashMap<&'a str, usize> = HashMap::new();
    let mut id_to_name: Vec<&'a str> = Vec::new();
    let mut eqs = Vec::with_capacity(instructions.len());

    for instr in instructions {
        match instr {
            Instruction::At { target, pos } => {
                let t = intern_name(target, &mut name_to_id, &mut id_to_name);
                eqs.push(IndexedEq::At {
                    target: t,
                    pos: *pos,
                });
            }
            Instruction::Offset {
                target,
                dx,
                dy,
                base,
            } => {
                let t = intern_name(target, &mut name_to_id, &mut id_to_name);
                let b = intern_name(base, &mut name_to_id, &mut id_to_name);
                eqs.push(IndexedEq::Offset {
                    target: t,
                    dx: *dx,
                    dy: *dy,
                    base: b,
                });
            }
            Instruction::Between {
                target,
                first,
                second,
            } => {
                let t = intern_name(target, &mut name_to_id, &mut id_to_name);
                let a = intern_name(first, &mut name_to_id, &mut id_to_name);
                let b = intern_name(second, &mut name_to_id, &mut id_to_name);
                eqs.push(IndexedEq::Between {
                    target: t,
                    first: a,
                    second: b,
                });
            }
        }
    }

    let target_id = *name_to_id
        .get(target)
        .ok_or_else(|| format!("Target location '{target}' does not appear in instructions"))?;

    let mut incident = vec![Vec::new(); id_to_name.len()];
    for (eq_idx, eq) in eqs.iter().enumerate() {
        match *eq {
            IndexedEq::At { target, .. } => incident[target].push(eq_idx),
            IndexedEq::Offset { target, base, .. } => {
                incident[target].push(eq_idx);
                if base != target {
                    incident[base].push(eq_idx);
                }
            }
            IndexedEq::Between {
                target,
                first,
                second,
            } => {
                incident[target].push(eq_idx);
                if first != target {
                    incident[first].push(eq_idx);
                }
                if second != target && second != first {
                    incident[second].push(eq_idx);
                }
            }
        }
    }

    let mut visited_var = vec![false; id_to_name.len()];
    let mut in_component_eq = vec![false; eqs.len()];
    let mut bfs = VecDeque::new();
    visited_var[target_id] = true;
    bfs.push_back(target_id);

    while let Some(v) = bfs.pop_front() {
        for &eq_idx in &incident[v] {
            if in_component_eq[eq_idx] {
                continue;
            }
            in_component_eq[eq_idx] = true;
            let neighbors: [Option<usize>; 3] = match eqs[eq_idx] {
                IndexedEq::At { target, .. } => [Some(target), None, None],
                IndexedEq::Offset { target, base, .. } => [Some(target), Some(base), None],
                IndexedEq::Between {
                    target,
                    first,
                    second,
                } => [Some(target), Some(first), Some(second)],
            };
            for maybe_u in neighbors {
                if let Some(u) = maybe_u
                    && !visited_var[u]
                {
                    visited_var[u] = true;
                    bfs.push_back(u);
                }
            }
        }
    }

    Ok((target_id, eqs, in_component_eq))
}

#[derive(Debug, Clone)]
struct PivotRow {
    terms: BTreeMap<usize, Rat>,
    rx: Rat,
    ry: Rat,
}

fn add_term(terms: &mut BTreeMap<usize, Rat>, col: usize, delta: Rat) -> Result<(), String> {
    if delta.is_zero() {
        return Ok(());
    }
    let updated = match terms.get(&col).copied() {
        Some(existing) => existing.add_or_sub(delta, true)?,
        None => delta,
    };
    if updated.is_zero() {
        terms.remove(&col);
    } else {
        terms.insert(col, updated);
    }
    Ok(())
}

fn subtract_scaled_row(
    terms: &mut BTreeMap<usize, Rat>,
    rx: &mut Rat,
    ry: &mut Rat,
    piv: &PivotRow,
    factor: Rat,
) -> Result<(), String> {
    for (&col, &coeff) in &piv.terms {
        let delta = factor.checked_mul(coeff)?;
        let neg_delta = Rat {
            num: -delta.num,
            den: delta.den,
        };
        add_term(terms, col, neg_delta)?;
    }
    *rx = rx.checked_sub(factor.checked_mul(piv.rx)?)?;
    *ry = ry.checked_sub(factor.checked_mul(piv.ry)?)?;
    Ok(())
}

/// Solves for the exact coordinates of `target` via sparse rational RREF over its
/// connected component, allowing underdetermined subgraphs and coupled equations.
fn solve_location(instructions: &[Instruction], target: &str) -> Result<Point, String> {
    let (target_id, eqs, in_component_eq) = build_target_component(instructions, target)?;
    let mut pivots: BTreeMap<usize, PivotRow> = BTreeMap::new();

    for (eq_idx, &in_comp) in in_component_eq.iter().enumerate() {
        if !in_comp {
            continue;
        }

        let mut row = BTreeMap::new();
        let (mut rx, mut ry) = match eqs[eq_idx] {
            IndexedEq::At { target, pos } => {
                add_term(&mut row, target, Rat::ONE)?;
                (Rat::from_i64(pos.0), Rat::from_i64(pos.1))
            }
            IndexedEq::Offset {
                target,
                dx,
                dy,
                base,
            } => {
                add_term(&mut row, target, Rat::ONE)?;
                add_term(&mut row, base, Rat { num: -1, den: 1 })?;
                (Rat::from_i64(dx), Rat::from_i64(dy))
            }
            IndexedEq::Between {
                target,
                first,
                second,
            } => {
                add_term(&mut row, target, Rat { num: 2, den: 1 })?;
                add_term(&mut row, first, Rat { num: -1, den: 1 })?;
                add_term(&mut row, second, Rat { num: -1, den: 1 })?;
                (Rat::ZERO, Rat::ZERO)
            }
        };

        let mut inserted_pivot = false;
        while let Some(&min_col) = row.keys().next() {
            if let Some(piv) = pivots.get(&min_col) {
                let factor = row[&min_col];
                subtract_scaled_row(&mut row, &mut rx, &mut ry, piv, factor)?;
            } else {
                let scale = row[&min_col];
                for val in row.values_mut() {
                    *val = val.checked_div(scale)?;
                }
                rx = rx.checked_div(scale)?;
                ry = ry.checked_div(scale)?;
                pivots.insert(min_col, PivotRow { terms: row, rx, ry });
                inserted_pivot = true;
                break;
            }
        }

        if !inserted_pivot && (!rx.is_zero() || !ry.is_zero()) {
            return Err(format!("Inconsistent equations in component of '{target}'"));
        }
    }

    // Back-substitute in descending pivot column order to obtain exact RREF.
    let pivot_cols: Vec<usize> = pivots.keys().copied().collect();
    for &col in pivot_cols.iter().rev() {
        let mut piv = pivots.remove(&col).expect("pivot exists");
        let subs: Vec<(usize, Rat)> = piv
            .terms
            .iter()
            .filter(|&(&k, _)| k != col && pivots.contains_key(&k))
            .map(|(&k, &v)| (k, v))
            .collect();
        for (k, factor) in subs {
            let higher = &pivots[&k];
            subtract_scaled_row(&mut piv.terms, &mut piv.rx, &mut piv.ry, higher, factor)?;
        }
        pivots.insert(col, piv);
    }

    let target_row = pivots
        .get(&target_id)
        .filter(|p| p.terms.len() == 1)
        .ok_or_else(|| format!("Location '{target}' could not be determined"))?;

    let context = format!("Target '{target}'");
    Ok((
        target_row.rx.to_exact_i64(&context)?,
        target_row.ry.to_exact_i64(&context)?,
    ))
}

/// Solves for `target` and formats its coordinates as `"x,y"`.
fn solve_target_formatted(input: &str, target: &str) -> Result<String, String> {
    let instructions = parse_instructions(input)?;
    let (x, y) = solve_location(&instructions, target)?;
    Ok(format!("{x},{y}"))
}

/// Solves Day 7 Part 1 by locating `SHOVEL` and formatting its coordinates as `"x,y"`.
fn part1(input: &str) -> Result<String, String> {
    solve_target_formatted(input, PART1_TARGET)
}

/// Solves Day 7 Part 2 by locating `X` and formatting its coordinates as `"x,y"`.
fn part2(input: &str) -> Result<String, String> {
    solve_target_formatted(input, PART2_TARGET)
}

/// Resolves `day07/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day07/`.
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    fn to_i64_point(x: i128, y: i128, context: &str) -> Result<Point, String> {
        let x64 = i64::try_from(x).map_err(|_| format!("{context}: x coordinate overflowed i64"))?;
        let y64 = i64::try_from(y).map_err(|_| format!("{context}: y coordinate overflowed i64"))?;
        Ok((x64, y64))
    }

    fn add_offset(base: Point, dx: i64, dy: i64) -> Result<Point, String> {
        to_i64_point(
            base.0 as i128 + dx as i128,
            base.1 as i128 + dy as i128,
            "Offset addition",
        )
    }

    fn midpoint(first: Point, second: Point) -> Result<Point, String> {
        let sx = first.0 as i128 + second.0 as i128;
        let sy = first.1 as i128 + second.1 as i128;
        if sx % 2 != 0 || sy % 2 != 0 {
            return Err(format!(
                "Non-integer midpoint between ({},{}) and ({},{})",
                first.0, first.1, second.0, second.1
            ));
        }
        to_i64_point(sx / 2, sy / 2, "Midpoint")
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum DfsState {
        Visiting,
        Visited(Point),
    }

    /// Independent top-down memoized forward DFS solver over LHS definitions.
    fn eval_forward_dfs<'a>(
        node: &'a str,
        by_lhs: &HashMap<&'a str, Vec<&'a Instruction>>,
        memo: &mut HashMap<&'a str, DfsState>,
    ) -> Result<Point, String> {
        if let Some(&state) = memo.get(node) {
            return match state {
                DfsState::Visiting => Err(format!("Cycle detected at '{node}'")),
                DfsState::Visited(pt) => Ok(pt),
            };
        }

        let defs = by_lhs
            .get(node)
            .ok_or_else(|| format!("No definition for '{node}'"))?;
        memo.insert(node, DfsState::Visiting);

        let mut resolved: Option<Point> = None;
        for instr in defs {
            let pt = match instr {
                Instruction::At { pos, .. } => *pos,
                Instruction::Offset { dx, dy, base, .. } => {
                    let bp = eval_forward_dfs(base.as_str(), by_lhs, memo)?;
                    add_offset(bp, *dx, *dy)?
                }
                Instruction::Between { first, second, .. } => {
                    let p1 = eval_forward_dfs(first.as_str(), by_lhs, memo)?;
                    let p2 = eval_forward_dfs(second.as_str(), by_lhs, memo)?;
                    midpoint(p1, p2)?
                }
            };
            if let Some(prev) = resolved {
                if prev != pt {
                    return Err(format!("Inconsistent definitions for '{node}'"));
                }
            } else {
                resolved = Some(pt);
            }
        }

        let pt = resolved.ok_or_else(|| format!("Empty definition list for '{node}'"))?;
        memo.insert(node, DfsState::Visited(pt));
        Ok(pt)
    }

    fn part1_dfs_reference(input: &str) -> Result<String, String> {
        let instructions = parse_instructions(input)?;
        let mut by_lhs: HashMap<&str, Vec<&Instruction>> = HashMap::new();
        for instr in &instructions {
            let lhs = match instr {
                Instruction::At { target, .. }
                | Instruction::Offset { target, .. }
                | Instruction::Between { target, .. } => target.as_str(),
            };
            by_lhs.entry(lhs).or_default().push(instr);
        }

        let mut memo = HashMap::new();
        let (x, y) = eval_forward_dfs(PART1_TARGET, &by_lhs, &mut memo)?;

        // Cross-check every instruction touching only resolved nodes.
        for instr in &instructions {
            match instr {
                Instruction::At { target, pos } => {
                    if let Some(&DfsState::Visited(pt)) = memo.get(target.as_str()) {
                        assert_eq!(pt, *pos);
                    }
                }
                Instruction::Offset {
                    target,
                    dx,
                    dy,
                    base,
                } => {
                    if let (Some(&DfsState::Visited(pt)), Some(&DfsState::Visited(pb))) =
                        (memo.get(target.as_str()), memo.get(base.as_str()))
                    {
                        assert_eq!(pt, add_offset(pb, *dx, *dy).unwrap());
                    }
                }
                Instruction::Between {
                    target,
                    first,
                    second,
                } => {
                    if let (
                        Some(&DfsState::Visited(pt)),
                        Some(&DfsState::Visited(p1)),
                        Some(&DfsState::Visited(p2)),
                    ) = (
                        memo.get(target.as_str()),
                        memo.get(first.as_str()),
                        memo.get(second.as_str()),
                    ) {
                        assert_eq!(pt, midpoint(p1, p2).unwrap());
                    }
                }
            }
        }

        Ok(format!("{x},{y}"))
    }

    struct OffsetUf {
        parent: Vec<usize>,
        offset: Vec<(i128, i128)>,
        origin: usize,
    }

    impl OffsetUf {
        fn new(num_vars: usize) -> Self {
            let total = num_vars + 1;
            Self {
                parent: (0..total).collect(),
                offset: vec![(0, 0); total],
                origin: num_vars,
            }
        }

        fn find(&mut self, u: usize) -> (usize, (i128, i128)) {
            if self.parent[u] == u {
                return (u, (0, 0));
            }
            let p = self.parent[u];
            let (root, po) = self.find(p);
            self.parent[u] = root;
            self.offset[u] = (self.offset[u].0 + po.0, self.offset[u].1 + po.1);
            (root, self.offset[u])
        }

        /// Enforces `val[u] - val[v] == (dx, dy)`, returning `Ok(true)` if newly merged.
        fn union(&mut self, u: usize, v: usize, dx: i128, dy: i128) -> Result<bool, String> {
            let (ru, ou) = self.find(u);
            let (rv, ov) = self.find(v);
            let rel_x = dx + ov.0 - ou.0;
            let rel_y = dy + ov.1 - ou.1;
            if ru == rv {
                if rel_x != 0 || rel_y != 0 {
                    return Err("UF conflict".to_string());
                }
                return Ok(false);
            }
            if ru == self.origin {
                self.parent[rv] = self.origin;
                self.offset[rv] = (-rel_x, -rel_y);
            } else {
                self.parent[ru] = rv;
                self.offset[ru] = (rel_x, rel_y);
            }
            Ok(true)
        }
    }

    /// Independent potential-graph (weighted Union-Find) + pairwise `Between` congruence
    /// reference solver (no matrices or rationals).
    fn solve_via_uf_congruence(instructions: &[Instruction], target: &str) -> Result<Point, String> {
        let (target_id, eqs, in_component_eq) = build_target_component(instructions, target)?;
        let num_vars = eqs
            .iter()
            .flat_map(|eq| match *eq {
                IndexedEq::At { target, .. } => [target, target, target],
                IndexedEq::Offset { target, base, .. } => [target, base, base],
                IndexedEq::Between {
                    target,
                    first,
                    second,
                } => [target, first, second],
            })
            .max()
            .map_or(0, |m| m + 1);

        let mut uf = OffsetUf::new(num_vars);
        let mut betweens = Vec::new();
        for (eq_idx, &in_comp) in in_component_eq.iter().enumerate() {
            if !in_comp {
                continue;
            }
            match eqs[eq_idx] {
                IndexedEq::At { target, pos } => {
                    uf.union(target, uf.origin, pos.0 as i128, pos.1 as i128)?;
                }
                IndexedEq::Offset {
                    target,
                    dx,
                    dy,
                    base,
                } => {
                    uf.union(target, base, dx as i128, dy as i128)?;
                }
                IndexedEq::Between {
                    target,
                    first,
                    second,
                } => betweens.push((target, first, second)),
            }
        }

        let mut changed = true;
        while changed {
            changed = false;
            for &(a, b, c) in &betweens {
                let (ra, (ax, ay)) = uf.find(a);
                let (rb, (bx, by)) = uf.find(b);
                let (rc, (cx, cy)) = uf.find(c);
                if rb == rc && ra != rb {
                    let sx = bx + cx;
                    let sy = by + cy;
                    if sx % 2 == 0
                        && sy % 2 == 0
                        && uf.union(ra, rb, sx / 2 - ax, sy / 2 - ay)?
                    {
                        changed = true;
                    }
                } else if ra == rb && rc != ra {
                    if uf.union(rc, ra, 2 * ax - bx - cx, 2 * ay - by - cy)? {
                        changed = true;
                    }
                } else if ra == rc
                    && rb != ra
                    && uf.union(rb, ra, 2 * ax - cx - bx, 2 * ay - cy - by)?
                {
                    changed = true;
                }
            }

            let mut by_pair: HashMap<(usize, usize), (usize, i128, i128)> = HashMap::new();
            let mut by_mid_end: HashMap<(usize, usize), (usize, i128, i128)> = HashMap::new();
            for &(a, b, c) in &betweens {
                let (ra, (ax, ay)) = uf.find(a);
                let (rb, (bx, by)) = uf.find(b);
                let (rc, (cx, cy)) = uf.find(c);
                let rhsx = bx + cx - 2 * ax;
                let rhsy = by + cy - 2 * ay;
                let pair_key = if rb <= rc { (rb, rc) } else { (rc, rb) };

                if let Some(&(prev_ra, prev_x, prev_y)) = by_pair.get(&pair_key) {
                    if ra != prev_ra {
                        let dx2 = rhsx - prev_x;
                        let dy2 = rhsy - prev_y;
                        if dx2 % 2 == 0
                            && dy2 % 2 == 0
                            && uf.union(ra, prev_ra, dx2 / 2, dy2 / 2)?
                        {
                            changed = true;
                        }
                    }
                } else {
                    by_pair.insert(pair_key, (ra, rhsx, rhsy));
                }

                for (end0, end1) in [(rb, rc), (rc, rb)] {
                    if let Some(&(prev_other, prev_x, prev_y)) = by_mid_end.get(&(ra, end0)) {
                        if end1 != prev_other && uf.union(end1, prev_other, prev_x - rhsx, prev_y - rhsy)?
                        {
                            changed = true;
                        }
                    } else {
                        by_mid_end.insert((ra, end0), (end1, rhsx, rhsy));
                    }
                }
            }
        }

        let (root, (x, y)) = uf.find(target_id);
        if root != uf.origin {
            return Err(format!("UF+congruence did not determine '{target}'"));
        }
        to_i64_point(x, y, "UF target")
    }

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), Ok("10185,13797".to_string()));
        let instructions = parse_instructions(EXAMPLE).expect("valid example");
        assert_eq!(solve_location(&instructions, "B"), Ok((10623, 13546)));
        assert_eq!(solve_location(&instructions, "D"), Ok((10501, 13717)));
        assert_eq!(solve_location(&instructions, "C"), Ok((10410, 13777)));
    }

    #[test]
    fn handles_edge_cases_and_reverse_deduction() {
        let input = "\r\n\
            BASE is at -10,-20\r\n\
            LEFT is -0,+10 from BASE\r\n\
            RIGHT is +20,-0 from BASE\r\n\
            SHOVEL is between LEFT and RIGHT\r\n\
            DECOY is at 1,1\r\n\
            DECOY is at 2,2\r\n\
            CYCA is +1,+1 from CYCB\r\n\
            CYCB is +1,+1 from CYCA\r\n\
            ORPHAN is between MISSINGA and MISSINGB\r\n";
        assert_eq!(part1(input), Ok("0,-15".to_string()));

        let reverse = "\
            A is at 100,200
            A is +30,-40 from B
            M is at 80,250
            M is between B and SHOVEL";
        assert_eq!(part1(reverse), Ok("90,260".to_string()));

        let self_between_and_dup = "\
            A is at 10,20
            SHOVEL is at 10,20
            A is between SHOVEL and SHOVEL
            SHOVEL is +0,+0 from A";
        assert_eq!(part1(self_between_and_dup), Ok("10,20".to_string()));
    }

    #[test]
    fn rejects_invalid_and_unsolvable_inputs() {
        assert!(part1("").is_err());
        assert!(part1("   \r\n\t ").is_err());
        assert!(part1("A at 1,2").is_err());
        assert!(part1("a is at 1,2").is_err());
        assert!(part1("A is at 1").is_err());
        assert!(part1("A is 1,+2 from B").is_err());
        assert!(part1("A is between B").is_err());
        assert!(part1("A is foo B").is_err());
        assert!(part1("A is at 1,2").is_err());
        assert!(part1("SHOVEL is +1,+1 from X\nX is -1,-1 from SHOVEL").is_err());
        assert!(part1("A is at 0,0\nB is at 1,0\nSHOVEL is between A and B").is_err());
        assert!(part1("A is at 0,0\nSHOVEL is +1,+0 from A\nSHOVEL is at 2,0").is_err());
    }

    #[test]
    fn matches_independent_dfs_reference() {
        assert_eq!(part1(EXAMPLE), part1_dfs_reference(EXAMPLE));

        let synthetic_dag = "\
            L1 is at 100,-50
            L2 is -20,+30 from L1
            L3 is +40,-10 from L1
            M1 is between L2 and L3
            M2 is +10,-20 from M1
            SHOVEL is between L1 and M2
            DEC1 is at 999,999
            DEC1 is at 0,0
            DEC2 is between UNKNOWNX and DEC1";
        assert_eq!(part1(synthetic_dag), part1_dfs_reference(synthetic_dag));

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let solved = part1(&real_input).expect("valid puzzle input");
            let dfs_ref = part1_dfs_reference(&real_input).expect("valid DFS reference");
            assert_eq!(solved, dfs_ref);
        }
    }

    #[test]
    fn part2_handles_congruence_coupled_systems_and_half_integer_decoys() {
        // Shared-offset & shared-midpoint congruence + underdetermined free branch + half-integer leaf.
        let congruence_and_decoys = "\
            ANCHOR is at 100,200
            DUPA is +5,-3 from U
            DUPA is +5,-3 from V
            MID is between U and W
            MID is between V and W
            DIFF is between V and FREEA
            U is +10,+20 from ANCHOR
            X is +1,-2 from V
            HALF is between ANCHOR and X
            FREEB is +7,-7 from FREEC";
        // U = (110, 220) => V = U = (110, 220) => X = (111, 218), even though HALF = (105.5, 209).
        assert_eq!(part2(congruence_and_decoys), Ok("111,218".to_string()));

        // Truly coupled 3-cycle of `between` equations:
        //   2A - B = P, 2B - C = Q, 2C - A = R.
        // Choose A = (10, 20), B = (30, -10), C = (-5, 40)
        // => P = (-10, 50), Q = (65, -60), R = (-20, 60), X = A + (3, -5) = (13, 15).
        let coupled_cycle = "\
            P is at -10,50
            Q is at 65,-60
            R is at -20,60
            A is between B and P
            B is between C and Q
            C is between A and R
            X is +3,-5 from A";
        assert_eq!(part2(coupled_cycle), Ok("13,15".to_string()));
    }

    #[test]
    fn part2_rejects_missing_underdetermined_non_integer_and_conflicting_x() {
        assert!(part2(EXAMPLE).is_err());
        assert!(part2("X is +1,+2 from UNKNOWN").is_err());
        assert!(part2("A is at 0,0\nB is at 1,0\nX is between A and B").is_err());
        assert!(part2("A is at 0,0\nX is +1,+0 from A\nX is at 2,0").is_err());
        assert!(part2("X is +1,+0 from X").is_err());
    }

    #[test]
    fn part2_matches_independent_uf_congruence_reference() {
        let synthetic_congruence = "\
            ORIGINREF is at 500,-300
            P is +12,-8 from U
            P is +12,-8 from V
            M is between U and Q
            M is between V and Q
            U is -20,+40 from ORIGINREF
            X is +100,-50 from V
            FREEA is between FREEB and V";
        let synth_instr = parse_instructions(synthetic_congruence).expect("valid synthetic");
        assert_eq!(
            solve_location(&synth_instr, PART2_TARGET),
            solve_via_uf_congruence(&synth_instr, PART2_TARGET)
        );

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let instructions = parse_instructions(&real_input).expect("valid puzzle input");
            assert_eq!(
                solve_location(&instructions, PART1_TARGET),
                solve_via_uf_congruence(&instructions, PART1_TARGET)
            );
            assert_eq!(
                solve_location(&instructions, PART2_TARGET),
                solve_via_uf_congruence(&instructions, PART2_TARGET)
            );
        }
    }
}
