use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Parsed rectangular forest map of trees (`#`) and open ground (`.`).
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    row_trees: Vec<Vec<usize>>,
    trees: Vec<(usize, usize)>,
}

impl Grid {
    /// Parses a forest grid, validating uniform row widths and valid map tiles.
    fn parse(input: &str) -> Result<Self, String> {
        let lines: Vec<&str> = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();

        if lines.is_empty() {
            return Ok(Self {
                width: 0,
                height: 0,
                cells: Vec::new(),
                row_trees: Vec::new(),
                trees: Vec::new(),
            });
        }

        let width = lines[0].chars().count();
        let height = lines.len();
        let mut cells = Vec::with_capacity(width * height);
        let mut row_trees = Vec::with_capacity(height);
        let mut trees = Vec::new();

        for (row_idx, line) in lines.iter().enumerate() {
            let row_len = line.chars().count();
            if row_len != width {
                return Err(format!(
                    "Row {row_idx} has length {row_len}, expected {width}"
                ));
            }

            let mut row_cols = Vec::new();
            for (col_idx, ch) in line.chars().enumerate() {
                let is_tree = match ch {
                    '#' => true,
                    '.' => false,
                    _ => return Err(format!("Invalid map tile '{ch}'")),
                };
                cells.push(is_tree);
                if is_tree {
                    row_cols.push(col_idx);
                    trees.push((row_idx, col_idx));
                }
            }
            row_trees.push(row_cols);
        }

        Ok(Self {
            width,
            height,
            cells,
            row_trees,
            trees,
        })
    }

    /// Returns whether the cell at `(row, col)` contains a tree.
    fn is_tree(&self, row: usize, col: usize) -> bool {
        row < self.height && col < self.width && self.cells[row * self.width + col]
    }

    /// Counts all grid-aligned squares whose four corners each contain a tree.
    fn count_aligned_squares(&self) -> u64 {
        let mut count = 0_u64;

        for r in 0..self.height {
            let max_side = self.height - 1 - r;
            if max_side == 0 {
                continue;
            }

            let cols = &self.row_trees[r];
            for (i, &c1) in cols.iter().enumerate() {
                for &c2 in &cols[i + 1..] {
                    let side = c2 - c1;
                    if side > max_side {
                        break;
                    }
                    if self.is_tree(r + side, c1) && self.is_tree(r + side, c2) {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    /// Counts all squares (axis-aligned or rotated) whose four corners each contain a tree.
    fn count_all_squares(&self) -> u64 {
        let mut count = 0_u64;

        for (i, &(r1, c1)) in self.trees.iter().enumerate() {
            for &(r2, c2) in &self.trees[i + 1..] {
                let dr = r2 - r1;
                if r2 + 1 >= self.height || dr > c1 {
                    break;
                }
                if c2 <= c1 {
                    continue;
                }
                let dc = c2 - c1;
                if r2 + dc < self.height
                    && self.is_tree(r1 + dc, c1 - dr)
                    && self.is_tree(r2 + dc, c2 - dr)
                {
                    count += 1;
                }
            }
        }

        count
    }
}

/// Solves Day 3 Part 1 by counting grid-aligned squares with trees at all four corners.
fn part1(input: &str) -> Result<u64, String> {
    Ok(Grid::parse(input)?.count_aligned_squares())
}

/// Solves Day 3 Part 2 by counting squares at any rotation with trees at all four corners.
fn part2(input: &str) -> Result<u64, String> {
    Ok(Grid::parse(input)?.count_all_squares())
}

/// Resolves `day03/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day03/`.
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

    fn naive_count_aligned_squares(grid: &Grid) -> u64 {
        let mut count = 0_u64;
        let limit = grid.height.min(grid.width);
        for r in 0..grid.height {
            for c in 0..grid.width {
                if !grid.is_tree(r, c) {
                    continue;
                }
                for side in 1..limit {
                    if r + side >= grid.height || c + side >= grid.width {
                        break;
                    }
                    if grid.is_tree(r, c + side)
                        && grid.is_tree(r + side, c)
                        && grid.is_tree(r + side, c + side)
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    #[test]
    fn part1_matches_single_square_examples() {
        let examples = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];

        for example in examples {
            assert_eq!(part1(example), Ok(1));
        }
    }

    #[test]
    fn part1_matches_two_square_examples() {
        let examples = [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];

        for example in examples {
            assert_eq!(part1(example), Ok(2));
        }
    }

    #[test]
    fn part1_matches_larger_examples() {
        let five = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let thirty = "#####\n#####\n#####\n#####\n#####";

        assert_eq!(part1(five), Ok(5));
        assert_eq!(part1(thirty), Ok(30));
    }

    #[test]
    fn part1_handles_empty_and_whitespace_inputs() {
        assert_eq!(part1(""), Ok(0));
        assert_eq!(part1("   \r\n\r\n  "), Ok(0));
        assert_eq!(
            part1("\r\n  #.#  \r\n\r\n  ...  \r\n  #.#  \r\n"),
            Ok(1)
        );
    }

    #[test]
    fn part1_handles_rectangular_grids() {
        let wide = "#####\n#####";
        let tall = "##\n##\n##\n##\n##";

        assert_eq!(part1(wide), Ok(4));
        assert_eq!(part1(tall), Ok(4));
    }

    #[test]
    fn part1_errors_on_invalid_tile_or_uneven_rows() {
        assert_eq!(part1("#.#\n.x.\n#.#"), Err("Invalid map tile 'x'".to_string()));
        assert_eq!(
            part1("#.#\n..\n#.#"),
            Err("Row 1 has length 2, expected 3".to_string())
        );
    }

    #[test]
    fn fast_counter_matches_naive_reference() {
        let grids = [
            "#####\n#####\n#####\n#####\n#####",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
            "#.#.#.#\n.#.#.#.\n###.###\n...#...\n#.#.#.#",
            "######\n######",
            "##\n#.\n##\n.#\n##",
        ];

        for raw in grids {
            let grid = Grid::parse(raw).expect("valid grid");
            assert_eq!(
                grid.count_aligned_squares(),
                naive_count_aligned_squares(&grid)
            );
        }
    }

    fn dist2(a: (usize, usize), b: (usize, usize)) -> usize {
        let dr = a.0.abs_diff(b.0);
        let dc = a.1.abs_diff(b.1);
        dr * dr + dc * dc
    }

    fn naive_count_all_squares(grid: &Grid) -> u64 {
        let n = grid.trees.len();
        let mut count = 0_u64;
        for a in 0..n {
            for b in (a + 1)..n {
                for c in (b + 1)..n {
                    for d in (c + 1)..n {
                        let pts = [grid.trees[a], grid.trees[b], grid.trees[c], grid.trees[d]];
                        let mut dists = [
                            dist2(pts[0], pts[1]),
                            dist2(pts[0], pts[2]),
                            dist2(pts[0], pts[3]),
                            dist2(pts[1], pts[2]),
                            dist2(pts[1], pts[3]),
                            dist2(pts[2], pts[3]),
                        ];
                        dists.sort_unstable();
                        if dists[0] > 0
                            && dists[0] == dists[1]
                            && dists[1] == dists[2]
                            && dists[2] == dists[3]
                            && dists[4] == dists[5]
                            && dists[4] == 2 * dists[0]
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn diagonal_count_all_squares(grid: &Grid) -> u64 {
        let n = grid.trees.len();
        let h = grid.height as isize;
        let w = grid.width as isize;
        let mut total = 0_u64;

        for i in 0..n {
            let (r1, c1) = (grid.trees[i].0 as isize, grid.trees[i].1 as isize);
            for j in (i + 1)..n {
                let (r2, c2) = (grid.trees[j].0 as isize, grid.trees[j].1 as isize);
                if (r1 + r2 + c1 + c2) & 1 != 0 {
                    continue;
                }
                let sum_r = r1 + r2;
                let sum_c = c1 + c2;
                let diff_r = r2 - r1;
                let diff_c = c2 - c1;

                let r3 = (sum_r - diff_c) / 2;
                let c3 = (sum_c + diff_r) / 2;
                let r4 = (sum_r + diff_c) / 2;
                let c4 = (sum_c - diff_r) / 2;

                if r3 >= 0
                    && r3 < h
                    && c3 >= 0
                    && c3 < w
                    && r4 >= 0
                    && r4 < h
                    && c4 >= 0
                    && c4 < w
                    && grid.is_tree(r3 as usize, c3 as usize)
                    && grid.is_tree(r4 as usize, c4 as usize)
                {
                    total += 1;
                }
            }
        }

        assert_eq!(total % 2, 0);
        total / 2
    }

    #[test]
    fn part2_matches_single_square_examples() {
        let examples = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ];

        for example in examples {
            assert_eq!(part2(example), Ok(1));
        }
    }

    #[test]
    fn part2_matches_six_square_examples() {
        let examples = [
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ];

        for example in examples {
            assert_eq!(part2(example), Ok(6));
        }
    }

    #[test]
    fn part2_matches_larger_and_mixed_examples() {
        let five = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        let seven_by_seven = "\
#######
#######
#######
#######
#######
#######
#######";
        let rotated_decoy = ".##..\n.##.#\n.....\n#.##.\n..##.";

        assert_eq!(part2(five), Ok(5));
        assert_eq!(part2(seven_by_seven), Ok(196));
        assert_eq!(part2(rotated_decoy), Ok(3));
    }

    #[test]
    fn part2_handles_empty_and_whitespace_inputs() {
        assert_eq!(part2(""), Ok(0));
        assert_eq!(part2("   \r\n\r\n  "), Ok(0));
        assert_eq!(
            part2("\r\n  .#.  \r\n\r\n  #.#  \r\n  .#.  \r\n"),
            Ok(1)
        );
    }

    #[test]
    fn part2_errors_on_invalid_tile_or_uneven_rows() {
        assert_eq!(part2("#.#\n.x.\n#.#"), Err("Invalid map tile 'x'".to_string()));
        assert_eq!(
            part2("#.#\n..\n#.#"),
            Err("Row 1 has length 2, expected 3".to_string())
        );
    }

    #[test]
    fn fast_part2_counter_matches_naive_and_diagonal_references() {
        let grids = [
            "#####\n#####\n#####\n#####\n#####",
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
            "#####\n#####",
            "##\n##\n##\n##\n##",
            "#####\n#####\n#####",
            "###\n###\n###\n###\n###",
            "#.#.#\n.#.#.\n#.#.#\n.#.#.\n#.#.#",
        ];

        for raw in grids {
            let grid = Grid::parse(raw).expect("valid grid");
            let fast = grid.count_all_squares();
            assert_eq!(fast, naive_count_all_squares(&grid));
            assert_eq!(fast, diagonal_count_all_squares(&grid));
        }
    }
}
