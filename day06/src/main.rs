use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PART2_ANCHORS: [(u64, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const PART2_TARGET_ID: u64 = 2026;

/// Undirected adjacency list representation of the airfield light wiring graph.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Graph {
    idx_to_id: Vec<u64>,
    adj: Vec<Vec<usize>>,
}

/// Parses a non-empty ASCII decimal digit token into `u64`.
fn parse_u64_digits(raw: &str, context: &str) -> Result<u64, String> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Invalid light ID '{raw}' in {context}"));
    }

    raw.parse::<u64>()
        .map_err(|_| format!("Light ID '{raw}' in {context} overflowed u64"))
}

/// Parses the wiring manual into a deduplicated, sorted undirected graph.
fn parse_graph(input: &str) -> Result<Graph, String> {
    let mut edges_by_id: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();

    for (line_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let line_no = line_idx + 1;
        let (lhs_raw, rhs_raw) = line
            .split_once('-')
            .ok_or_else(|| format!("Line {line_no}: expected '<id>-<neighbors>' in '{line}'"))?;

        let u = parse_u64_digits(lhs_raw, &format!("line {line_no} source"))?;
        edges_by_id.entry(u).or_default();

        for token in rhs_raw.split(',') {
            let v = parse_u64_digits(token, &format!("line {line_no} neighbor"))?;
            if u == v {
                return Err(format!("Line {line_no}: self-loop on light {u}"));
            }
            edges_by_id.entry(u).or_default().insert(v);
            edges_by_id.entry(v).or_default().insert(u);
        }
    }

    if edges_by_id.is_empty() {
        return Err("Input does not contain any lights".to_string());
    }

    let idx_to_id: Vec<u64> = edges_by_id.keys().copied().collect();
    let id_to_idx: BTreeMap<u64, usize> = idx_to_id
        .iter()
        .enumerate()
        .map(|(idx, &id)| (id, idx))
        .collect();

    let adj = edges_by_id
        .into_values()
        .map(|neighbors| {
            neighbors
                .into_iter()
                .map(|neighbor_id| id_to_idx[&neighbor_id])
                .collect()
        })
        .collect();

    Ok(Graph { idx_to_id, adj })
}

/// Returns the single matching element from `iter`, or an error if zero or multiple match.
fn take_unique<I: Iterator<Item = usize>>(mut iter: I, context: &str) -> Result<usize, String> {
    let first = iter
        .next()
        .ok_or_else(|| format!("Expected unique vertex for {context}, found none"))?;
    if iter.next().is_some() {
        return Err(format!(
            "Expected unique vertex for {context}, found multiple"
        ));
    }
    Ok(first)
}

/// Validates square-grid invariants (vertex count, edge count, and degree distribution).
fn validate_grid_shape(graph: &Graph) -> Result<usize, String> {
    let v = graph.idx_to_id.len();
    let n = v.isqrt();
    if n < 2 || n * n != v {
        return Err(format!(
            "Expected a square grid with at least 4 lights, found {v} lights"
        ));
    }

    let degree_sum: usize = graph.adj.iter().map(Vec::len).sum();
    let expected_edges = 2 * n * (n - 1);
    if degree_sum != 2 * expected_edges {
        return Err(format!(
            "Expected {expected_edges} wires for a {n}x{n} grid, found {}",
            degree_sum / 2
        ));
    }

    let mut deg2 = 0usize;
    let mut deg3 = 0usize;
    let mut deg4 = 0usize;
    for (idx, neighbors) in graph.adj.iter().enumerate() {
        match neighbors.len() {
            2 => deg2 += 1,
            3 => deg3 += 1,
            4 => deg4 += 1,
            deg => {
                return Err(format!(
                    "Light {} has invalid grid degree {deg}",
                    graph.idx_to_id[idx]
                ));
            }
        }
    }

    let expected_deg3 = 4 * (n - 2);
    let expected_deg4 = (n - 2) * (n - 2);
    if deg2 != 4 || deg3 != expected_deg3 || deg4 != expected_deg4 {
        return Err(format!(
            "Degree distribution (2:{deg2}, 3:{deg3}, 4:{deg4}) does not match {n}x{n} grid (2:4, 3:{expected_deg3}, 4:{expected_deg4})"
        ));
    }

    Ok(n)
}

/// Verifies that every cell in `grid` has the exact orthogonal neighborhood recorded in `graph`.
fn verify_grid_isomorphism(graph: &Graph, grid: &[Vec<usize>]) -> Result<(), String> {
    let n = grid.len();
    for r in 0..n {
        for c in 0..n {
            let u = grid[r][c];
            let mut expected = Vec::with_capacity(4);
            if r > 0 {
                expected.push(grid[r - 1][c]);
            }
            if r + 1 < n {
                expected.push(grid[r + 1][c]);
            }
            if c > 0 {
                expected.push(grid[r][c - 1]);
            }
            if c + 1 < n {
                expected.push(grid[r][c + 1]);
            }
            expected.sort_unstable();

            if graph.adj[u] != expected {
                return Err(format!(
                    "Grid isomorphism check failed at ({r}, {c}) for light {}",
                    graph.idx_to_id[u]
                ));
            }
        }
    }
    Ok(())
}

/// Unfolds the tangled wiring graph into an `N x N` grid of light IDs and verifies full isomorphism.
fn unfold_grid(graph: &Graph) -> Result<Vec<Vec<u64>>, String> {
    let n = validate_grid_shape(graph)?;
    let v = graph.idx_to_id.len();
    let mut grid = vec![vec![0usize; n]; n];
    let mut placed = vec![false; v];

    let start = (0..v)
        .find(|&u| graph.adj[u].len() == 2)
        .ok_or_else(|| "Missing degree-2 corner light".to_string())?;
    grid[0][0] = start;
    placed[start] = true;

    let right = graph.adj[start][0];
    let down = graph.adj[start][1];
    grid[0][1] = right;
    grid[1][0] = down;
    placed[right] = true;
    placed[down] = true;

    for c in 1..(n - 1) {
        let cur = grid[0][c];
        let next = take_unique(
            graph.adj[cur]
                .iter()
                .copied()
                .filter(|&nb| !placed[nb] && graph.adj[nb].len() <= 3),
            &format!("top border step after column {c}"),
        )?;
        grid[0][c + 1] = next;
        placed[next] = true;
    }
    if graph.adj[grid[0][n - 1]].len() != 2 {
        return Err("Top-right grid corner does not have degree 2".to_string());
    }

    for r in 1..(n - 1) {
        let cur = grid[r][0];
        let next = take_unique(
            graph.adj[cur]
                .iter()
                .copied()
                .filter(|&nb| !placed[nb] && graph.adj[nb].len() <= 3),
            &format!("left border step after row {r}"),
        )?;
        grid[r + 1][0] = next;
        placed[next] = true;
    }
    if graph.adj[grid[n - 1][0]].len() != 2 {
        return Err("Bottom-left grid corner does not have degree 2".to_string());
    }

    for r in 1..n {
        for c in 1..n {
            let up = grid[r - 1][c];
            let left = grid[r][c - 1];
            let cand = take_unique(
                graph.adj[up]
                    .iter()
                    .copied()
                    .filter(|&nb| !placed[nb] && graph.adj[left].binary_search(&nb).is_ok()),
                &format!("grid cell ({r}, {c})"),
            )?;
            grid[r][c] = cand;
            placed[cand] = true;
        }
    }

    if !placed.iter().all(|&p| p) {
        return Err("Not all lights were placed into the unfolded grid".to_string());
    }

    verify_grid_isomorphism(graph, &grid)?;

    Ok(grid
        .into_iter()
        .map(|row| row.into_iter().map(|idx| graph.idx_to_id[idx]).collect())
        .collect())
}

/// Solves Day 6 Part 1 by returning the ID of the light at the exact center of the grid.
fn part1(input: &str) -> Result<u64, String> {
    let graph = parse_graph(input)?;
    let grid = unfold_grid(&graph)?;
    let n = grid.len();
    if n % 2 == 0 {
        return Err(format!(
            "Grid dimension {n}x{n} is even and has no unique middle light"
        ));
    }

    Ok(grid[n / 2][n / 2])
}

/// Finds the `(row, col)` coordinates of `light_id` inside the unfolded grid.
fn find_light_position(grid: &[Vec<u64>], light_id: u64) -> Result<(i128, i128), String> {
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            if id == light_id {
                return Ok((r as i128, c as i128));
            }
        }
    }
    Err(format!("Light {light_id} not found in unfolded grid"))
}

/// Maps `target_id` to Cartesian `(x, y)` by solving the square-grid orientation from 3 anchors.
fn locate_light_after_orientation(
    grid: &[Vec<u64>],
    anchors: [(u64, (i64, i64)); 3],
    target_id: u64,
) -> Result<(i64, i64), String> {
    let (r1, c1) = find_light_position(grid, anchors[0].0)?;
    let (r2, c2) = find_light_position(grid, anchors[1].0)?;
    let (r3, c3) = find_light_position(grid, anchors[2].0)?;
    let (rt, ct) = find_light_position(grid, target_id)?;

    let x1 = i128::from(anchors[0].1.0);
    let y1 = i128::from(anchors[0].1.1);
    let x2 = i128::from(anchors[1].1.0);
    let y2 = i128::from(anchors[1].1.1);
    let x3 = i128::from(anchors[2].1.0);
    let y3 = i128::from(anchors[2].1.1);

    let dr2 = r2 - r1;
    let dc2 = c2 - c1;
    let dx2 = x2 - x1;
    let dy2 = y2 - y1;

    let dr3 = r3 - r1;
    let dc3 = c3 - c1;
    let dx3 = x3 - x1;
    let dy3 = y3 - y1;

    let det = dr2 * dc3 - dc2 * dr3;
    if det == 0 {
        return Err("Anchor lights are collinear and do not uniquely determine orientation".to_string());
    }

    let ux_num = dx2 * dc3 - dc2 * dx3;
    let vx_num = dr2 * dx3 - dx2 * dr3;
    let uy_num = dy2 * dc3 - dc2 * dy3;
    let vy_num = dr2 * dy3 - dy2 * dr3;

    if ux_num * vx_num + uy_num * vy_num != 0 {
        return Err("Anchor target coordinates do not form orthogonal grid axes".to_string());
    }

    let len_u_sq = ux_num * ux_num + uy_num * uy_num;
    let len_v_sq = vx_num * vx_num + vy_num * vy_num;
    if len_u_sq == 0 || len_u_sq != len_v_sq {
        return Err("Anchor target coordinates do not have equal non-zero wire lengths".to_string());
    }

    let num_x = (rt - r1) * ux_num + (ct - c1) * vx_num;
    let num_y = (rt - r1) * uy_num + (ct - c1) * vy_num;
    if num_x % det != 0 || num_y % det != 0 {
        return Err("Oriented target light does not land on integer coordinates".to_string());
    }

    let x = i64::try_from(x1 + num_x / det)
        .map_err(|_| "Oriented X coordinate overflowed i64".to_string())?;
    let y = i64::try_from(y1 + num_y / det)
        .map_err(|_| "Oriented Y coordinate overflowed i64".to_string())?;
    Ok((x, y))
}

/// Unfolds the grid and computes the oriented coordinates of `target_id` from `anchors`.
fn solve_part2_with_anchors(
    input: &str,
    anchors: [(u64, (i64, i64)); 3],
    target_id: u64,
) -> Result<(i64, i64), String> {
    let graph = parse_graph(input)?;
    let grid = unfold_grid(&graph)?;
    locate_light_after_orientation(&grid, anchors, target_id)
}

/// Solves Day 6 Part 2 by returning the oriented coordinates of light `2026` as `"x,y"`.
fn part2(input: &str) -> Result<String, String> {
    let (x, y) = solve_part2_with_anchors(input, PART2_ANCHORS, PART2_TARGET_ID)?;
    Ok(format!("{x},{y}"))
}

/// Resolves `day06/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day06/`.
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
    use std::collections::VecDeque;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    fn bfs_distances(adj: &[Vec<usize>], starts: &[usize]) -> Vec<Option<usize>> {
        let mut dist = vec![None; adj.len()];
        let mut queue = VecDeque::new();
        for &start in starts {
            if dist[start].is_none() {
                dist[start] = Some(0);
                queue.push_back(start);
            }
        }
        while let Some(u) = queue.pop_front() {
            let next_d = dist[u].expect("visited distance") + 1;
            for &v in &adj[u] {
                if dist[v].is_none() {
                    dist[v] = Some(next_d);
                    queue.push_back(v);
                }
            }
        }
        dist
    }

    fn center_via_bfs_reference(input: &str) -> Result<u64, String> {
        let graph = parse_graph(input)?;
        let n = validate_grid_shape(&graph)?;
        if n % 2 == 0 {
            return Err("Even grid has no center".to_string());
        }

        let corners: Vec<usize> = (0..graph.idx_to_id.len())
            .filter(|&u| graph.adj[u].len() == 2)
            .collect();
        if corners.len() != 4 {
            return Err("Expected 4 corners".to_string());
        }

        let corner_dists: Vec<Vec<Option<usize>>> = corners
            .iter()
            .map(|&c| bfs_distances(&graph.adj, &[c]))
            .collect();
        let corner_matches: Vec<usize> = (0..graph.idx_to_id.len())
            .filter(|&u| corner_dists.iter().all(|d| d[u] == Some(n - 1)))
            .collect();
        if corner_matches.len() != 1 {
            return Err(format!(
                "Expected unique vertex at distance {} from all 4 corners, found {}",
                n - 1,
                corner_matches.len()
            ));
        }

        let boundary: Vec<usize> = (0..graph.idx_to_id.len())
            .filter(|&u| graph.adj[u].len() <= 3)
            .collect();
        let boundary_dists = bfs_distances(&graph.adj, &boundary);
        let expected_depth = (n - 1) / 2;
        let max_depth = boundary_dists
            .iter()
            .copied()
            .flatten()
            .max()
            .ok_or_else(|| "Unreachable vertices from boundary".to_string())?;
        if max_depth != expected_depth {
            return Err(format!(
                "Expected max boundary distance {expected_depth}, got {max_depth}"
            ));
        }

        let boundary_matches: Vec<usize> = boundary_dists
            .iter()
            .enumerate()
            .filter_map(|(u, &d)| (d == Some(expected_depth)).then_some(u))
            .collect();
        if boundary_matches.len() != 1 {
            return Err(format!(
                "Expected unique center from boundary BFS, found {}",
                boundary_matches.len()
            ));
        }

        if corner_matches[0] != boundary_matches[0] {
            return Err("Corner BFS and boundary BFS disagreed on center".to_string());
        }

        Ok(graph.idx_to_id[corner_matches[0]])
    }

    fn make_synthetic_grid_input(n: usize, seed: u64) -> (String, u64) {
        let total = n * n;
        let mut ids: Vec<u64> = (0..total)
            .map(|i| (i as u64) * 13 + if i == 0 { 0 } else { 10 })
            .collect();
        if total > 3 {
            ids[3] = 2026 + seed;
        }

        let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        for i in (1..total).rev() {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let j = (state as usize) % (i + 1);
            ids.swap(i, j);
        }

        let mut lines = Vec::new();
        for r in 0..n {
            for c in 0..n {
                let u = ids[r * n + c];
                let mut neighbors = Vec::new();
                if r + 1 < n {
                    neighbors.push(ids[(r + 1) * n + c]);
                }
                if c + 1 < n {
                    neighbors.push(ids[r * n + c + 1]);
                }
                if !neighbors.is_empty() {
                    let rhs = neighbors
                        .into_iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    lines.push(format!("{u}-{rhs}"));
                }
            }
        }

        for i in (1..lines.len()).rev() {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let j = (state as usize) % (i + 1);
            lines.swap(i, j);
        }

        let center = ids[(n / 2) * n + (n / 2)];
        (lines.join("\n"), center)
    }

    fn match_d4_anchors(
        p: [(i64, i64); 3],
        pt: (i64, i64),
        anchors: [(u64, (i64, i64)); 3],
    ) -> Result<(i64, i64), String> {
        const D4: [(i64, i64, i64, i64); 8] = [
            (1, 0, 0, 1),
            (1, 0, 0, -1),
            (-1, 0, 0, 1),
            (-1, 0, 0, -1),
            (0, 1, 1, 0),
            (0, 1, -1, 0),
            (0, -1, 1, 0),
            (0, -1, -1, 0),
        ];

        let mut matches = Vec::new();
        for &(a, b, c, d) in &D4 {
            let map_pt = |(r, col): (i64, i64)| -> (i64, i64) { (a * r + b * col, c * r + d * col) };
            let m0 = map_pt(p[0]);
            let m1 = map_pt(p[1]);
            let m2 = map_pt(p[2]);
            let off_x = anchors[0].1.0 - m0.0;
            let off_y = anchors[0].1.1 - m0.1;

            if (m1.0 + off_x, m1.1 + off_y) == anchors[1].1
                && (m2.0 + off_x, m2.1 + off_y) == anchors[2].1
            {
                let mt = map_pt(pt);
                matches.push((mt.0 + off_x, mt.1 + off_y));
            }
        }

        if matches.len() != 1 {
            return Err(format!(
                "Expected unique D4 symmetry match, found {}",
                matches.len()
            ));
        }
        Ok(matches[0])
    }

    fn orient_via_d4_reference(
        grid: &[Vec<u64>],
        anchors: [(u64, (i64, i64)); 3],
        target_id: u64,
    ) -> Result<(i64, i64), String> {
        let pos = |id: u64| -> Result<(i64, i64), String> {
            let (r, c) = find_light_position(grid, id)?;
            Ok((r as i64, c as i64))
        };

        let p = [pos(anchors[0].0)?, pos(anchors[1].0)?, pos(anchors[2].0)?];
        let pt = pos(target_id)?;
        match_d4_anchors(p, pt, anchors)
    }

    fn orient_via_corner_bfs_and_d4(
        graph: &Graph,
        anchors: [(u64, (i64, i64)); 3],
        target_id: u64,
    ) -> Result<(i64, i64), String> {
        let n = validate_grid_shape(graph)? as i64;
        let c0 = (0..graph.idx_to_id.len())
            .find(|&u| graph.adj[u].len() == 2)
            .ok_or_else(|| "Missing corner c0".to_string())?;
        let d0 = bfs_distances(&graph.adj, &[c0]);
        let c1 = (0..graph.idx_to_id.len())
            .find(|&u| graph.adj[u].len() == 2 && d0[u] == Some((n - 1) as usize))
            .ok_or_else(|| "Missing adjacent corner c1 at distance n - 1".to_string())?;
        let d1 = bfs_distances(&graph.adj, &[c1]);

        let coords_of = |id: u64| -> Result<(i64, i64), String> {
            let u = graph
                .idx_to_id
                .binary_search(&id)
                .map_err(|_| format!("Light {id} not in graph"))?;
            let a = d0[u].ok_or_else(|| format!("Unreachable from c0: {id}"))? as i64;
            let b = d1[u].ok_or_else(|| format!("Unreachable from c1: {id}"))? as i64;
            let r_num = a + b - (n - 1);
            let c_num = a - b + (n - 1);
            if r_num < 0 || c_num < 0 || r_num % 2 != 0 || c_num % 2 != 0 {
                return Err(format!("Non-grid BFS coordinates for light {id}"));
            }
            Ok((r_num / 2, c_num / 2))
        };

        let p = [
            coords_of(anchors[0].0)?,
            coords_of(anchors[1].0)?,
            coords_of(anchors[2].0)?,
        ];
        let pt = coords_of(target_id)?;
        match_d4_anchors(p, pt, anchors)
    }

    fn trilaterate_via_bfs_manhattan(
        graph: &Graph,
        anchors: [(u64, (i64, i64)); 3],
        target_id: u64,
    ) -> Result<Vec<(i64, i64)>, String> {
        let index_of = |id: u64| -> Result<usize, String> {
            graph
                .idx_to_id
                .binary_search(&id)
                .map_err(|_| format!("Light {id} not in graph"))
        };

        let a_idx = [
            index_of(anchors[0].0)?,
            index_of(anchors[1].0)?,
            index_of(anchors[2].0)?,
        ];
        let t_idx = index_of(target_id)?;

        let dists: Vec<Vec<Option<usize>>> = a_idx
            .iter()
            .map(|&idx| bfs_distances(&graph.adj, &[idx]))
            .collect();

        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            let graph_d = dists[i][a_idx[j]]
                .ok_or_else(|| "Anchors are disconnected".to_string())? as i64;
            let manhattan_d = (anchors[i].1.0 - anchors[j].1.0).abs()
                + (anchors[i].1.1 - anchors[j].1.1).abs();
            if graph_d != manhattan_d {
                return Err(format!(
                    "Pairwise anchor graph distance {graph_d} != Manhattan distance {manhattan_d}"
                ));
            }
        }

        let d1 = dists[0][t_idx].ok_or_else(|| "Target unreachable from anchor 1".to_string())?
            as i64;
        let d2 = dists[1][t_idx].ok_or_else(|| "Target unreachable from anchor 2".to_string())?
            as i64;
        let d3 = dists[2][t_idx].ok_or_else(|| "Target unreachable from anchor 3".to_string())?
            as i64;

        let (x1, y1) = anchors[0].1;
        let (x2, y2) = anchors[1].1;
        let (x3, y3) = anchors[2].1;

        let mut candidates = Vec::new();
        for dx in -d1..=d1 {
            let rem = d1 - dx.abs();
            let dy_options: &[i64] = if rem == 0 { &[0] } else { &[-rem, rem] };
            for &dy in dy_options {
                let x = x1 + dx;
                let y = y1 + dy;
                if (x - x2).abs() + (y - y2).abs() == d2 && (x - x3).abs() + (y - y3).abs() == d3
                {
                    candidates.push((x, y));
                }
            }
        }

        Ok(candidates)
    }

    #[test]
    fn part1_matches_example() {
        let graph = parse_graph(EXAMPLE).expect("valid example graph");
        let grid = unfold_grid(&graph).expect("valid 3x3 grid");
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(part1(EXAMPLE), Ok(6));
    }

    #[test]
    fn part2_matches_example() {
        let example_anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(
            solve_part2_with_anchors(EXAMPLE, example_anchors, 7),
            Ok((12, 22))
        );
    }

    #[test]
    fn part2_handles_all_d4_orientations_and_edges() {
        let (input, _) = make_synthetic_grid_input(5, 77);
        let graph = parse_graph(&input).expect("valid 5x5 graph");
        let grid = unfold_grid(&graph).expect("valid 5x5 grid");

        let id1 = grid[0][0];
        let id2 = grid[1][4];
        let id3 = grid[4][1];
        let target = grid[3][2];

        let d4_matrices = [
            (1_i64, 0_i64, 0_i64, 1_i64),
            (1, 0, 0, -1),
            (-1, 0, 0, 1),
            (-1, 0, 0, -1),
            (0, 1, 1, 0),
            (0, 1, -1, 0),
            (0, -1, 1, 0),
            (0, -1, -1, 0),
        ];

        for (idx, &(a, b, c, d)) in d4_matrices.iter().enumerate() {
            let off_x = (idx as i64) * 100 - 350;
            let off_y = (idx as i64) * -75 + 210;
            let transform = |r: i64, col: i64| (a * r + b * col + off_x, c * r + d * col + off_y);
            let anchors = [
                (id1, transform(0, 0)),
                (id2, transform(1, 4)),
                (id3, transform(4, 1)),
            ];
            let expected = transform(3, 2);
            assert_eq!(
                solve_part2_with_anchors(&input, anchors, target),
                Ok(expected),
                "D4 orientation {idx} failed"
            );
        }

        // Pythagorean rotation: u = (3, 4), v = (-4, 3) with translation (-10, 25).
        let pyth = |r: i64, c: i64| (3 * r - 4 * c - 10, 4 * r + 3 * c + 25);
        assert_eq!(
            solve_part2_with_anchors(
                &input,
                [(id1, pyth(0, 0)), (id2, pyth(1, 4)), (id3, pyth(4, 1))],
                target
            ),
            Ok(pyth(3, 2))
        );

        // Uniform scaling: u = (2, 0), v = (0, 2).
        let scaled = |r: i64, c: i64| (2 * r + 5, 2 * c - 7);
        assert_eq!(
            solve_part2_with_anchors(
                &input,
                [
                    (id1, scaled(0, 0)),
                    (id2, scaled(1, 4)),
                    (id3, scaled(4, 1)),
                ],
                target
            ),
            Ok(scaled(3, 2))
        );

        // Missing anchor or target ID.
        assert!(
            solve_part2_with_anchors(
                &input,
                [(999_999, (0, 0)), (id2, (1, 4)), (id3, (4, 1))],
                target
            )
            .is_err()
        );
        assert!(
            solve_part2_with_anchors(
                &input,
                [(id1, (0, 0)), (id2, (1, 4)), (id3, (4, 1))],
                999_999
            )
            .is_err()
        );

        // Collinear anchors: (0,0), (0,2), (0,4).
        assert!(
            solve_part2_with_anchors(
                &input,
                [
                    (grid[0][0], (0, 0)),
                    (grid[0][2], (0, 2)),
                    (grid[0][4], (0, 4)),
                ],
                target
            )
            .is_err()
        );

        // Sheared / non-orthogonal axes: u = (1, 0), v = (1, 1).
        let sheared = |r: i64, c: i64| (r + c, c);
        assert!(
            solve_part2_with_anchors(
                &input,
                [
                    (id1, sheared(0, 0)),
                    (id2, sheared(1, 4)),
                    (id3, sheared(4, 1)),
                ],
                target
            )
            .is_err()
        );

        // Unequal wire lengths: u = (1, 0), v = (0, 2).
        let stretched = |r: i64, c: i64| (r, 2 * c);
        assert!(
            solve_part2_with_anchors(
                &input,
                [
                    (id1, stretched(0, 0)),
                    (id2, stretched(1, 4)),
                    (id3, stretched(4, 1)),
                ],
                target
            )
            .is_err()
        );

        // Non-integer target result: anchors spaced by 2 in grid coordinates, 1 in target space.
        assert!(
            solve_part2_with_anchors(
                &input,
                [
                    (grid[0][0], (0, 0)),
                    (grid[2][0], (1, 0)),
                    (grid[0][2], (0, 1)),
                ],
                grid[1][1]
            )
            .is_err()
        );
    }

    #[test]
    fn part2_matches_independent_d4_and_bfs_trilateration_reference() {
        let example_anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let example_graph = parse_graph(EXAMPLE).expect("valid example graph");
        let example_grid = unfold_grid(&example_graph).expect("valid example grid");
        let example_solved =
            solve_part2_with_anchors(EXAMPLE, example_anchors, 7).expect("valid example solve");
        let example_d4 =
            orient_via_d4_reference(&example_grid, example_anchors, 7).expect("valid example D4");
        let example_bfs_d4 = orient_via_corner_bfs_and_d4(&example_graph, example_anchors, 7)
            .expect("valid example corner-BFS D4");
        let example_tri = trilaterate_via_bfs_manhattan(&example_graph, example_anchors, 7)
            .expect("valid example trilateration");
        assert_eq!(example_solved, example_d4);
        assert_eq!(example_solved, example_bfs_d4);
        assert_eq!(example_tri, vec![example_solved]);

        let d4_matrices = [
            (0_i64, -1_i64, 1_i64, 0_i64),
            (-1, 0, 0, 1),
            (0, 1, -1, 0),
            (1, 0, 0, -1),
        ];
        for ((n, seed), &(a, b, c, d)) in [(3, 11), (5, 22), (7, 33), (11, 44)]
            .into_iter()
            .zip(d4_matrices.iter())
        {
            let (input, _) = make_synthetic_grid_input(n, seed);
            let graph = parse_graph(&input).expect("valid synthetic graph");
            let grid = unfold_grid(&graph).expect("valid synthetic grid");
            let p1 = (0_usize, 1_usize);
            let p2 = (n - 1, 0_usize);
            let p3 = (1_usize, n - 1);
            let pt = (n / 2, n - 2);
            let map = |r: usize, col: usize| -> (i64, i64) {
                let (ri, ci) = (r as i64, col as i64);
                (a * ri + b * ci + 50, c * ri + d * ci - 30)
            };
            let anchors = [
                (grid[p1.0][p1.1], map(p1.0, p1.1)),
                (grid[p2.0][p2.1], map(p2.0, p2.1)),
                (grid[p3.0][p3.1], map(p3.0, p3.1)),
            ];
            let target_id = grid[pt.0][pt.1];

            let solved =
                solve_part2_with_anchors(&input, anchors, target_id).expect("valid synthetic p2");
            let d4_ref = orient_via_d4_reference(&grid, anchors, target_id)
                .expect("valid synthetic D4");
            let bfs_d4_ref = orient_via_corner_bfs_and_d4(&graph, anchors, target_id)
                .expect("valid synthetic corner-BFS D4");
            let tri = trilaterate_via_bfs_manhattan(&graph, anchors, target_id)
                .expect("valid synthetic trilateration");

            assert_eq!(solved, d4_ref, "D4 mismatch on {n}x{n}");
            assert_eq!(solved, bfs_d4_ref, "corner-BFS D4 mismatch on {n}x{n}");
            assert!(
                tri.contains(&solved),
                "trilateration {tri:?} missing {solved:?} on {n}x{n}"
            );
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let graph = parse_graph(&real_input).expect("valid puzzle graph");
            let grid = unfold_grid(&graph).expect("valid puzzle grid");
            let solved = solve_part2_with_anchors(&real_input, PART2_ANCHORS, PART2_TARGET_ID)
                .expect("valid puzzle Part 2");
            let d4_ref = orient_via_d4_reference(&grid, PART2_ANCHORS, PART2_TARGET_ID)
                .expect("valid D4 on puzzle");
            let bfs_d4_ref =
                orient_via_corner_bfs_and_d4(&graph, PART2_ANCHORS, PART2_TARGET_ID)
                    .expect("valid corner-BFS D4 on puzzle");
            let tri = trilaterate_via_bfs_manhattan(&graph, PART2_ANCHORS, PART2_TARGET_ID)
                .expect("valid trilateration on puzzle");

            assert_eq!(solved, d4_ref);
            assert_eq!(solved, bfs_d4_ref);
            assert!(tri.contains(&solved));
            assert_eq!(
                part2(&real_input).expect("formatted Part 2"),
                format!("{},{}", solved.0, solved.1)
            );
        }
    }

    #[test]
    fn handles_arbitrary_ids_duplicates_and_even_grids() {
        let crlf_with_duplicates = "\r\n0-2026,10\r\n\r\n2026-0,50\r\n10-50,0\r\n50-2026,10\r\n";
        let g2 = parse_graph(crlf_with_duplicates).expect("valid 2x2 graph");
        let unfolded2 = unfold_grid(&g2).expect("valid 2x2 grid");
        assert_eq!(unfolded2.len(), 2);
        assert!(part1(crlf_with_duplicates).is_err());

        let (grid4_input, _) = make_synthetic_grid_input(4, 42);
        let g4 = parse_graph(&grid4_input).expect("valid 4x4 graph");
        assert_eq!(unfold_grid(&g4).expect("valid 4x4 grid").len(), 4);
        assert!(part1(&grid4_input).is_err());
    }

    #[test]
    fn rejects_invalid_and_non_grid_inputs() {
        assert!(part1("").is_err());
        assert!(part1("   \r\n  \t ").is_err());
        assert!(part1("1,2").is_err());
        assert!(part1("1-").is_err());
        assert!(part1("1-2,").is_err());
        assert!(part1("1-,2").is_err());
        assert!(part1("1-a").is_err());
        assert!(part1("-1-2").is_err());
        assert!(part1("1-1").is_err());

        // 2x3 rectangular grid (6 lights) is not a square grid.
        let rect_2x3 = "1-2,4\n2-3,5\n3-6\n4-5\n5-6";
        assert!(part1(rect_2x3).is_err());

        // 3x3 grid missing one edge (6-9 removed).
        let missing_wire = "7-8\n6-8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert!(part1(missing_wire).is_err());

        // 3x3 grid with an extra diagonal edge (4-6).
        let extra_diagonal = "7-8\n6-9,8,4\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert!(part1(extra_diagonal).is_err());

        // Disconnected 9-vertex graph (C4 + K3 + edge? Make 4 deg-2, 4 deg-3, 1 deg-4?):
        // Component 1: C4 (1-2-3-4-1 -> 4 deg-2)
        // Component 2: K5 (5 vertices, each deg-4) -> wrong deg3 count; still rejected!
        let disconnected = "1-2,4\n2-3\n3-4\n5-6,7,8,9\n6-7,8,9\n7-8,9\n8-9";
        assert!(part1(disconnected).is_err());
    }

    #[test]
    fn matches_independent_bfs_reference() {
        assert_eq!(part1(EXAMPLE), center_via_bfs_reference(EXAMPLE));

        for (n, seed) in [(3, 1), (5, 2), (7, 3), (11, 4)] {
            let (input, expected_center) = make_synthetic_grid_input(n, seed);
            let solved = part1(&input).expect("valid synthetic grid");
            let bfs_ref = center_via_bfs_reference(&input).expect("valid BFS center");
            assert_eq!(solved, expected_center, "mismatch on {n}x{n} grid");
            assert_eq!(solved, bfs_ref, "BFS mismatch on {n}x{n} grid");
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let solved = part1(&real_input).expect("valid puzzle input");
            let bfs_ref = center_via_bfs_reference(&real_input).expect("valid BFS on puzzle input");
            assert_eq!(solved, bfs_ref);
        }
    }
}
