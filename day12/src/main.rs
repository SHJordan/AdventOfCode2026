use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const START_ROOM: char = 'T';
const PART1_EXPANSIONS: usize = 8;

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;

const DR: [isize; 4] = [-1, 0, 1, 0];
const DC: [isize; 4] = [0, 1, 0, -1];

/// Returns the opposite cardinal direction index (`N <-> S`, `E <-> W`).
const fn opposite(dir: usize) -> usize {
    (dir + 2) % 4
}

type DistMatrix = [[Option<u128>; 4]; 4];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    name: char,
    rec_grid: Vec<usize>,
    mun_grid: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Workshop {
    rec_size: usize,
    mun_size: usize,
    openings: [(usize, usize); 4],
    start_room: usize,
    rooms: Vec<Room>,
}

struct ParsedRoom {
    name: char,
    rec_chars: Vec<char>,
    mun_grid: Vec<u8>,
}

/// Disjoint Set Union (Union-Find) for verifying perimeter port connectivity invariants.
struct Dsu {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl Dsu {
    /// Creates a new DSU with `len` singleton components `0..len`.
    fn new(len: usize) -> Self {
        Self {
            parent: (0..len).collect(),
            rank: vec![0; len],
        }
    }

    /// Finds the representative root of `x` with path halving.
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    /// Unions the components containing `a` and `b`.
    fn union(&mut self, a: usize, b: usize) {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return;
        }
        if self.rank[ra] < self.rank[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        if self.rank[ra] == self.rank[rb] {
            self.rank[ra] += 1;
        }
    }
}

/// Splits input text into blank-line-separated paragraphs of trimmed non-empty lines.
fn split_paragraphs(input: &str) -> Vec<Vec<&str>> {
    let mut paragraphs = Vec::new();
    let mut current = Vec::new();

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if !current.is_empty() {
                paragraphs.push(current);
                current = Vec::new();
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }

    paragraphs
}

/// Parses a room header paragraph of the form `Room "<c>":`.
fn parse_room_header(lines: &[&str]) -> Result<char, String> {
    if lines.len() != 1 {
        return Err(format!(
            "Expected a single-line room header, found {} lines",
            lines.len()
        ));
    }
    let line = lines[0];
    let inner = line
        .strip_prefix("Room \"")
        .and_then(|s| s.strip_suffix("\":"))
        .ok_or_else(|| format!("Invalid room header '{line}'"))?;
    let mut chars = inner.chars();
    let (Some(name), None) = (chars.next(), chars.next()) else {
        return Err(format!(
            "Room name in header '{line}' must be a single character"
        ));
    };
    Ok(name)
}

/// Parses a square recursive template grid into row-major room characters and its side length.
fn parse_recursive_grid(lines: &[&str], room_name: char) -> Result<(Vec<char>, usize), String> {
    let size = lines.len();
    if size == 0 {
        return Err(format!("Room '{room_name}': recursive grid cannot be empty"));
    }
    let mut cells = Vec::with_capacity(size * size);
    for (row_idx, &line) in lines.iter().enumerate() {
        let row_len = line.chars().count();
        if row_len != size {
            return Err(format!(
                "Room '{room_name}': recursive grid row {row_idx} has width {row_len}, expected {size}"
            ));
        }
        cells.extend(line.chars());
    }
    Ok((cells, size))
}

/// Finds the unique empty cell (`.`) along an outer wall, rejecting walls with 0 or 2+ openings.
fn find_unique_wall_opening<I>(
    room_name: char,
    wall_name: &str,
    coords: I,
    mun_grid: &[u8],
    mun_size: usize,
) -> Result<(usize, usize), String>
where
    I: Iterator<Item = (usize, usize)>,
{
    let mut opening = None;
    for (r, c) in coords {
        if mun_grid[r * mun_size + c] == b'.' {
            if opening.is_some() {
                return Err(format!(
                    "Room '{room_name}': {wall_name} wall has multiple openings"
                ));
            }
            opening = Some((r, c));
        }
    }
    opening.ok_or_else(|| format!("Room '{room_name}': {wall_name} wall has no opening"))
}

/// Parses a square mundane grid (`#`/`.`), returning its bytes, side length, and 4 wall openings.
fn parse_mundane_grid(
    lines: &[&str],
    room_name: char,
) -> Result<(Vec<u8>, usize, [(usize, usize); 4]), String> {
    let size = lines.len();
    if size < 3 {
        return Err(format!(
            "Room '{room_name}': mundane grid side length {size} must be at least 3"
        ));
    }

    let mut grid = Vec::with_capacity(size * size);
    for (row_idx, &line) in lines.iter().enumerate() {
        if line.len() != size {
            return Err(format!(
                "Room '{room_name}': mundane grid row {row_idx} has width {}, expected {size}",
                line.len()
            ));
        }
        for b in line.bytes() {
            if b != b'#' && b != b'.' {
                return Err(format!(
                    "Room '{room_name}': invalid mundane tile '{}'",
                    b as char
                ));
            }
            grid.push(b);
        }
    }

    let last = size - 1;
    for &(r, c) in &[(0, 0), (0, last), (last, 0), (last, last)] {
        if grid[r * size + c] != b'#' {
            return Err(format!(
                "Room '{room_name}': corner ({r}, {c}) of mundane grid must be a wall '#'"
            ));
        }
    }

    let north = find_unique_wall_opening(room_name, "north", (0..size).map(|c| (0, c)), &grid, size)?;
    let east =
        find_unique_wall_opening(room_name, "east", (0..size).map(|r| (r, last)), &grid, size)?;
    let south =
        find_unique_wall_opening(room_name, "south", (0..size).map(|c| (last, c)), &grid, size)?;
    let west =
        find_unique_wall_opening(room_name, "west", (0..size).map(|r| (r, 0)), &grid, size)?;

    if north.1 != south.1 {
        return Err(format!(
            "Room '{room_name}': north opening col {} does not align with south opening col {}",
            north.1, south.1
        ));
    }
    if west.0 != east.0 {
        return Err(format!(
            "Room '{room_name}': west opening row {} does not align with east opening row {}",
            west.0, east.0
        ));
    }

    Ok((grid, size, [north, east, south, west]))
}

/// Parses the entire Day 12 schematic into a validated `Workshop`.
fn parse_workshop(input: &str) -> Result<Workshop, String> {
    let paragraphs = split_paragraphs(input);
    if paragraphs.is_empty() {
        return Err("Schematic input is empty".to_string());
    }
    if paragraphs.len() % 3 != 0 {
        return Err(format!(
            "Expected groups of 3 paragraphs per room, found {} paragraphs",
            paragraphs.len()
        ));
    }

    let mut name_to_idx: HashMap<char, usize> = HashMap::new();
    let mut parsed_rooms = Vec::with_capacity(paragraphs.len() / 3);
    let mut rec_size_opt: Option<usize> = None;
    let mut mun_size_opt: Option<usize> = None;
    let mut openings_opt: Option<[(usize, usize); 4]> = None;

    for chunk in paragraphs.chunks_exact(3) {
        let name = parse_room_header(&chunk[0])?;
        if name_to_idx.contains_key(&name) {
            return Err(format!("Duplicate room definition for '{name}'"));
        }

        let (rec_chars, rec_size) = parse_recursive_grid(&chunk[1], name)?;
        match rec_size_opt {
            Some(expected) if expected != rec_size => {
                return Err(format!(
                    "Room '{name}': recursive grid size {rec_size} differs from {expected}"
                ));
            }
            None => rec_size_opt = Some(rec_size),
            _ => {}
        }

        let (mun_grid, mun_size, openings) = parse_mundane_grid(&chunk[2], name)?;
        match mun_size_opt {
            Some(expected) if expected != mun_size => {
                return Err(format!(
                    "Room '{name}': mundane grid size {mun_size} differs from {expected}"
                ));
            }
            None => mun_size_opt = Some(mun_size),
            _ => {}
        }
        match openings_opt {
            Some(expected) if expected != openings => {
                return Err(format!(
                    "Room '{name}': wall openings {openings:?} differ from {expected:?}"
                ));
            }
            None => openings_opt = Some(openings),
            _ => {}
        }

        name_to_idx.insert(name, parsed_rooms.len());
        parsed_rooms.push(ParsedRoom {
            name,
            rec_chars,
            mun_grid,
        });
    }

    let start_room = *name_to_idx
        .get(&START_ROOM)
        .ok_or_else(|| format!("Starting room '{START_ROOM}' is missing from schematic"))?;

    let mut rooms = Vec::with_capacity(parsed_rooms.len());
    for pr in parsed_rooms {
        let mut rec_grid = Vec::with_capacity(pr.rec_chars.len());
        for ch in pr.rec_chars {
            let idx = *name_to_idx.get(&ch).ok_or_else(|| {
                format!(
                    "Room '{}' references undefined room '{ch}'",
                    pr.name
                )
            })?;
            rec_grid.push(idx);
        }
        rooms.push(Room {
            name: pr.name,
            rec_grid,
            mun_grid: pr.mun_grid,
        });
    }

    Ok(Workshop {
        rec_size: rec_size_opt.expect("non-empty paragraphs guarantees rec_size"),
        mun_size: mun_size_opt.expect("non-empty paragraphs guarantees mun_size"),
        openings: openings_opt.expect("non-empty paragraphs guarantees openings"),
        start_room,
        rooms,
    })
}

/// Computes all-pairs shortest path distances between the 4 outer wall openings of a mundane room.
fn compute_mundane_distances(
    room: &Room,
    mun_size: usize,
    openings: [(usize, usize); 4],
) -> DistMatrix {
    let mut mat = [[None; 4]; 4];
    let total = mun_size * mun_size;
    let mut dist = vec![None; total];
    let mut queue = VecDeque::new();

    for (src_dir, &(sr, sc)) in openings.iter().enumerate() {
        dist.fill(None);
        queue.clear();

        let start = sr * mun_size + sc;
        dist[start] = Some(0u128);
        queue.push_back(start);

        while let Some(u) = queue.pop_front() {
            let r = u / mun_size;
            let c = u % mun_size;
            let d = dist[u].expect("queued cell has distance");

            for dir in 0..4 {
                let nr = r as isize + DR[dir];
                let nc = c as isize + DC[dir];
                if nr < 0 || nr >= mun_size as isize || nc < 0 || nc >= mun_size as isize {
                    continue;
                }
                let ni = (nr as usize) * mun_size + (nc as usize);
                if room.mun_grid[ni] == b'.' && dist[ni].is_none() {
                    dist[ni] = Some(d + 1);
                    queue.push_back(ni);
                }
            }
        }

        for (dst_dir, &(er, ec)) in openings.iter().enumerate() {
            mat[src_dir][dst_dir] = dist[er * mun_size + ec];
        }
    }

    mat
}

/// Verifies that every non-center outer perimeter port is isolated from all other perimeter ports.
///
/// By induction over expansion levels, this guarantees that non-center seam openings on
/// subroom boundaries are dead ends and cannot participate in paths crossing between subrooms.
fn verify_active_center_invariant(
    rec_grid: &[usize],
    rec_size: usize,
    dists: &[DistMatrix],
    room_name: char,
    level: usize,
) -> Result<(), String> {
    if rec_size % 2 == 0 {
        return Err(format!(
            "Active-center invariant requires odd recursive grid size, found {rec_size} at level {level}"
        ));
    }

    let total_verts = rec_size * rec_size * 4;
    let mut dsu = Dsu::new(total_verts);

    for r in 0..rec_size {
        for c in 0..rec_size {
            let cell = r * rec_size + c;
            let base = cell * 4;
            let mat = &dists[rec_grid[cell]];
            for a in 0..4 {
                for b in (a + 1)..4 {
                    if mat[a][b].is_some() {
                        dsu.union(base + a, base + b);
                    }
                }
            }
            if c + 1 < rec_size {
                dsu.union(base + EAST, (cell + 1) * 4 + WEST);
            }
            if r + 1 < rec_size {
                dsu.union(base + SOUTH, (cell + rec_size) * 4 + NORTH);
            }
        }
    }

    let mid = rec_size / 2;
    let last = rec_size - 1;
    let mut perimeter_ports = Vec::with_capacity(4 * rec_size);
    for idx in 0..rec_size {
        perimeter_ports.push(((0 * rec_size + idx) * 4 + NORTH, idx == mid));
        perimeter_ports.push(((idx * rec_size + last) * 4 + EAST, idx == mid));
        perimeter_ports.push(((last * rec_size + idx) * 4 + SOUTH, idx == mid));
        perimeter_ports.push(((idx * rec_size + 0) * 4 + WEST, idx == mid));
    }

    let mut perim_count = vec![0usize; total_verts];
    for &(port_v, _) in &perimeter_ports {
        let root = dsu.find(port_v);
        perim_count[root] += 1;
    }

    for &(port_v, is_center) in &perimeter_ports {
        if !is_center && perim_count[dsu.find(port_v)] > 1 {
            return Err(format!(
                "Active-center invariant violated at level {level} in room '{room_name}': non-center perimeter port connects to another perimeter port"
            ));
        }
    }

    Ok(())
}

/// Runs multi-source Dijkstra over the `4 * rec_size^2` subroom port graph.
fn run_subgrid_dijkstra(
    rec_grid: &[usize],
    rec_size: usize,
    dists: &[DistMatrix],
    sources: &[usize],
) -> Result<Vec<Option<u128>>, String> {
    let total_verts = rec_size * rec_size * 4;
    let mut dist = vec![None; total_verts];
    let mut heap = BinaryHeap::new();

    for &src in sources {
        if dist[src].is_none() {
            dist[src] = Some(0);
            heap.push(Reverse((0u128, src)));
        }
    }

    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u].is_some_and(|best| d > best) {
            continue;
        }
        let cell = u / 4;
        let port = u % 4;
        let r = cell / rec_size;
        let c = cell % rec_size;
        let mat = &dists[rec_grid[cell]];

        for (p2, &weight_opt) in mat[port].iter().enumerate() {
            if p2 == port {
                continue;
            }
            if let Some(weight) = weight_opt {
                let nd = d
                    .checked_add(weight)
                    .ok_or_else(|| "Distance overflow during intra-room transition".to_string())?;
                let v = cell * 4 + p2;
                if dist[v].is_none_or(|cur| nd < cur) {
                    dist[v] = Some(nd);
                    heap.push(Reverse((nd, v)));
                }
            }
        }

        let nr = r as isize + DR[port];
        let nc = c as isize + DC[port];
        if nr >= 0 && nr < rec_size as isize && nc >= 0 && nc < rec_size as isize {
            let v = ((nr as usize) * rec_size + (nc as usize)) * 4 + opposite(port);
            let nd = d
                .checked_add(1)
                .ok_or_else(|| "Distance overflow across room seam".to_string())?;
            if dist[v].is_none_or(|cur| nd < cur) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }

    Ok(dist)
}

/// Returns the 4 center outer perimeter port vertex indices `[N, E, S, W]` for an odd `rec_size`.
const fn center_perimeter_ports(rec_size: usize) -> [usize; 4] {
    let mid = rec_size / 2;
    let last = rec_size - 1;
    [
        (0 * rec_size + mid) * 4 + NORTH,
        (mid * rec_size + last) * 4 + EAST,
        (last * rec_size + mid) * 4 + SOUTH,
        (mid * rec_size + 0) * 4 + WEST,
    ]
}

/// Computes the level-`level` `4 x 4` center-port distance matrices from `prev_dists`.
fn advance_level(
    workshop: &Workshop,
    prev_dists: &[DistMatrix],
    level: usize,
) -> Result<Vec<DistMatrix>, String> {
    let mut next_dists = Vec::with_capacity(workshop.rooms.len());
    for room in &workshop.rooms {
        verify_active_center_invariant(
            &room.rec_grid,
            workshop.rec_size,
            prev_dists,
            room.name,
            level,
        )?;
        let centers = center_perimeter_ports(workshop.rec_size);
        let mut mat = [[None; 4]; 4];
        for (sp, &src_v) in centers.iter().enumerate() {
            let dists_from_sp =
                run_subgrid_dijkstra(&room.rec_grid, workshop.rec_size, prev_dists, &[src_v])?;
            for (ep, &dst_v) in centers.iter().enumerate() {
                mat[sp][ep] = dists_from_sp[dst_v];
            }
        }
        next_dists.push(mat);
    }
    Ok(next_dists)
}

/// Computes the fewest steps from any empty cell on the leftmost wall to any on the rightmost wall
/// after `expansions` recursive expansions starting from room `T`.
fn solve_with_expansions(workshop: &Workshop, expansions: usize) -> Result<u128, String> {
    let mut dists: Vec<DistMatrix> = workshop
        .rooms
        .iter()
        .map(|room| compute_mundane_distances(room, workshop.mun_size, workshop.openings))
        .collect();

    for level in 1..=expansions {
        dists = advance_level(workshop, &dists, level)?;
    }

    let root = &workshop.rooms[workshop.start_room];
    let s = workshop.rec_size;
    let west_sources: Vec<usize> = (0..s).map(|r| (r * s) * 4 + WEST).collect();
    let dist_from_west = run_subgrid_dijkstra(&root.rec_grid, s, &dists, &west_sources)?;

    let east_col = s - 1;
    (0..s)
        .filter_map(|r| dist_from_west[(r * s + east_col) * 4 + EAST])
        .min()
        .ok_or_else(|| {
            format!(
                "No path found from leftmost column to rightmost column after {expansions} expansions"
            )
        })
}

/// Solves Day 12 Part 1 by performing 8 recursive expansions on room `T` before mundane deployment.
fn part1(input: &str) -> Result<u128, String> {
    let workshop = parse_workshop(input)?;
    solve_with_expansions(&workshop, PART1_EXPANSIONS)
}

/// Resolves `day12/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day12/`.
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

    println!("Part 1: {answer1}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    /// Independent brute-force solver that expands the workshop to the full 2D `#`/`.` grid
    /// and computes the shortest path from any `.` in column `0` to any `.` in the rightmost column.
    fn reference_materialized_bfs(workshop: &Workshop, expansions: usize) -> Option<u128> {
        let s = workshop.rec_size;
        let m = workshop.mun_size;
        let mut room_grid = vec![workshop.start_room];
        let mut room_dim = 1usize;

        for _ in 0..=expansions {
            let next_dim = room_dim * s;
            let mut next_grid = vec![0usize; next_dim * next_dim];
            for gr in 0..room_dim {
                for gc in 0..room_dim {
                    let tmpl = &workshop.rooms[room_grid[gr * room_dim + gc]].rec_grid;
                    for sr in 0..s {
                        for sc in 0..s {
                            next_grid[(gr * s + sr) * next_dim + (gc * s + sc)] =
                                tmpl[sr * s + sc];
                        }
                    }
                }
            }
            room_grid = next_grid;
            room_dim = next_dim;
        }

        let grid_dim = room_dim * m;
        let mut full_grid = vec![b'#'; grid_dim * grid_dim];
        for gr in 0..room_dim {
            for gc in 0..room_dim {
                let mun = &workshop.rooms[room_grid[gr * room_dim + gc]].mun_grid;
                for mr in 0..m {
                    let dst_row = (gr * m + mr) * grid_dim + gc * m;
                    let src_row = mr * m;
                    full_grid[dst_row..dst_row + m].copy_from_slice(&mun[src_row..src_row + m]);
                }
            }
        }

        let mut dist = vec![u128::MAX; grid_dim * grid_dim];
        let mut queue = VecDeque::new();
        for r in 0..grid_dim {
            let idx = r * grid_dim;
            if full_grid[idx] == b'.' {
                dist[idx] = 0;
                queue.push_back(idx);
            }
        }

        let last_col = grid_dim - 1;
        while let Some(u) = queue.pop_front() {
            let r = u / grid_dim;
            let c = u % grid_dim;
            let d = dist[u];
            if c == last_col {
                return Some(d);
            }
            for dir in 0..4 {
                let nr = r as isize + DR[dir];
                let nc = c as isize + DC[dir];
                if nr < 0 || nr >= grid_dim as isize || nc < 0 || nc >= grid_dim as isize {
                    continue;
                }
                let ni = (nr as usize) * grid_dim + (nc as usize);
                if full_grid[ni] == b'.' && dist[ni] == u128::MAX {
                    dist[ni] = d + 1;
                    queue.push_back(ni);
                }
            }
        }

        None
    }

    /// Independent O(K^2) linear-scan Dijkstra on the port graph without `BinaryHeap` or `Dsu`.
    fn linear_scan_dijkstra(
        rec_grid: &[usize],
        rec_size: usize,
        dists: &[DistMatrix],
        sources: &[usize],
    ) -> Vec<Option<u128>> {
        let total_verts = rec_size * rec_size * 4;
        let mut dist = vec![None; total_verts];
        let mut frontier = Vec::new();

        for &src in sources {
            if dist[src].is_none() {
                dist[src] = Some(0);
                frontier.push(src);
            }
        }

        while !frontier.is_empty() {
            let mut best_pos = 0;
            let mut best_d = dist[frontier[0]].expect("frontier node has distance");
            for (pos, &v) in frontier.iter().enumerate().skip(1) {
                let d = dist[v].expect("frontier node has distance");
                if d < best_d {
                    best_d = d;
                    best_pos = pos;
                }
            }
            let u = frontier.swap_remove(best_pos);

            let cell = u / 4;
            let port = u % 4;
            let r = cell / rec_size;
            let c = cell % rec_size;
            let mat = &dists[rec_grid[cell]];

            for (p2, &w_opt) in mat[port].iter().enumerate() {
                if let Some(w) = w_opt {
                    let v = cell * 4 + p2;
                    let nd = best_d + w;
                    if dist[v].is_none() {
                        dist[v] = Some(nd);
                        frontier.push(v);
                    } else if dist[v].is_some_and(|cur| nd < cur) {
                        dist[v] = Some(nd);
                    }
                }
            }

            let nr = r as isize + DR[port];
            let nc = c as isize + DC[port];
            if nr >= 0 && nr < rec_size as isize && nc >= 0 && nc < rec_size as isize {
                let v = ((nr as usize) * rec_size + (nc as usize)) * 4 + opposite(port);
                let nd = best_d + 1;
                if dist[v].is_none() {
                    dist[v] = Some(nd);
                    frontier.push(v);
                } else if dist[v].is_some_and(|cur| nd < cur) {
                    dist[v] = Some(nd);
                }
            }
        }

        dist
    }

    /// Independent recursive solver using `linear_scan_dijkstra` for cross-checking.
    fn reference_linear_dijkstra_recursive(
        workshop: &Workshop,
        expansions: usize,
    ) -> Option<u128> {
        let mut dists: Vec<DistMatrix> = workshop
            .rooms
            .iter()
            .map(|room| compute_mundane_distances(room, workshop.mun_size, workshop.openings))
            .collect();

        let s = workshop.rec_size;
        let centers = center_perimeter_ports(s);
        for _ in 0..expansions {
            let mut next_dists = Vec::with_capacity(workshop.rooms.len());
            for room in &workshop.rooms {
                let mut mat = [[None; 4]; 4];
                for (sp, &src_v) in centers.iter().enumerate() {
                    let d = linear_scan_dijkstra(&room.rec_grid, s, &dists, &[src_v]);
                    for (ep, &dst_v) in centers.iter().enumerate() {
                        mat[sp][ep] = d[dst_v];
                    }
                }
                next_dists.push(mat);
            }
            dists = next_dists;
        }

        let root = &workshop.rooms[workshop.start_room];
        let west_sources: Vec<usize> = (0..s).map(|r| (r * s) * 4 + WEST).collect();
        let d = linear_scan_dijkstra(&root.rec_grid, s, &dists, &west_sources);
        (0..s).filter_map(|r| d[(r * s + (s - 1)) * 4 + EAST]).min()
    }

    #[test]
    fn example_walkthrough_and_part1_match_statement() {
        let workshop = parse_workshop(EXAMPLE).unwrap();
        assert_eq!(solve_with_expansions(&workshop, 0), Ok(40));
        assert_eq!(solve_with_expansions(&workshop, 1), Ok(222));
        assert_eq!(solve_with_expansions(&workshop, 2), Ok(1168));
        assert_eq!(part1(EXAMPLE), Ok(19_472_200));
    }

    #[test]
    fn matches_independent_materialized_bfs() {
        let example_ws = parse_workshop(EXAMPLE).unwrap();
        for expansions in 0..=2 {
            assert_eq!(
                Some(solve_with_expansions(&example_ws, expansions).unwrap()),
                reference_materialized_bfs(&example_ws, expansions),
                "example mismatch at expansions={expansions}"
            );
        }

        if let Ok(raw) = fs::read_to_string(default_input_path()) {
            let input_ws = parse_workshop(&raw).unwrap();
            assert_eq!(
                Some(solve_with_expansions(&input_ws, 0).unwrap()),
                reference_materialized_bfs(&input_ws, 0)
            );
        }
    }

    #[test]
    fn matches_independent_linear_dijkstra_solver() {
        let example_ws = parse_workshop(EXAMPLE).unwrap();
        for expansions in 0..=PART1_EXPANSIONS {
            assert_eq!(
                Some(solve_with_expansions(&example_ws, expansions).unwrap()),
                reference_linear_dijkstra_recursive(&example_ws, expansions),
                "example linear mismatch at expansions={expansions}"
            );
        }

        if let Ok(raw) = fs::read_to_string(default_input_path()) {
            let input_ws = parse_workshop(&raw).unwrap();
            for expansions in 0..=PART1_EXPANSIONS {
                assert_eq!(
                    Some(solve_with_expansions(&input_ws, expansions).unwrap()),
                    reference_linear_dijkstra_recursive(&input_ws, expansions),
                    "input linear mismatch at expansions={expansions}"
                );
            }
        }
    }

    #[test]
    fn cyclic_multi_route_and_different_rec_mun_sizes() {
        // 3x3 recursive grids with 7x7 mundane grids (rec_size != mun_size).
        // Room T forks at (1,0)=H into a Top branch via A and a Bottom branch via B,
        // rejoining at (1,2)=H.
        // At expansions=0: A (W-E=6) beats B (W-E=8), so Top gives 34 < Bottom 36.
        // At expansions=1: H,C,D,E,F all expand to 20, A detours across 5 subrooms (34),
        // while B goes straight (26), so Bottom gives 110 < Top 118!
        let schematic = "\
Room \"T\":

CAD
HZH
EBF

###.###
#######
#######
.......
#######
#######
###.###

Room \"H\":

ZHZ
HHH
ZHZ

###.###
###.###
###.###
.......
###.###
###.###
###.###

Room \"C\":

ZZZ
ZHH
ZHZ

###.###
#######
#######
.##....
###.###
###.###
###.###

Room \"D\":

ZZZ
HHZ
ZHZ

###.###
#######
#######
....##.
###.###
###.###
###.###

Room \"E\":

ZHZ
ZHH
ZZZ

###.###
###.###
###.###
.##....
#######
#######
###.###

Room \"F\":

ZHZ
HHZ
ZZZ

###.###
###.###
###.###
....##.
#######
#######
###.###

Room \"A\":

CAD
FZE
ZZZ

###.###
#######
#######
.......
#######
#######
###.###

Room \"B\":

ZZZ
BBB
ZZZ

###.###
#######
#.....#
..###..
#######
#######
###.###

Room \"Z\":

ZZZ
ZZZ
ZZZ

###.###
#######
#######
.#####.
#######
#######
###.###
";
        let ws = parse_workshop(schematic).unwrap();
        assert_eq!(ws.rec_size, 3);
        assert_eq!(ws.mun_size, 7);

        let d0 = solve_with_expansions(&ws, 0).unwrap();
        let d1 = solve_with_expansions(&ws, 1).unwrap();
        assert_eq!(d0, 34);
        assert_eq!(d1, 110);
        assert_eq!(Some(d0), reference_materialized_bfs(&ws, 0));
        assert_eq!(Some(d1), reference_materialized_bfs(&ws, 1));
    }

    #[test]
    fn handles_crlf_extra_blank_lines_and_case_sensitivity() {
        let crlf = EXAMPLE.replace('\n', "\r\n");
        let padded = format!("\r\n\r\n{crlf}\r\n\r\n");
        assert_eq!(part1(&padded), Ok(19_472_200));

        // Ensure 't' and 'T' remain distinct room definitions.
        let ws = parse_workshop(&padded).unwrap();
        assert_eq!(ws.rooms.len(), 4);
        assert_ne!(
            ws.rooms.iter().position(|r| r.name == 'T'),
            ws.rooms.iter().position(|r| r.name == 't')
        );
    }

    #[test]
    fn rejects_unreachable_and_invariant_violations() {
        let unreachable_input = "\
Room \"T\":

TTT
TTT
TTT

##.##
#####
.###.
#####
##.##
";
        let ws = parse_workshop(unreachable_input).unwrap();
        assert!(solve_with_expansions(&ws, 0).is_err());

        // Even rec_size (2x2) passes at expansions=0, but fails invariant for expansions >= 1.
        let even_rec = "\
Room \"T\":

TT
TT

##.##
#####
.....
#####
##.##
";
        let even_ws = parse_workshop(even_rec).unwrap();
        assert_eq!(Some(solve_with_expansions(&even_ws, 0).unwrap()), reference_materialized_bfs(&even_ws, 0));
        assert!(solve_with_expansions(&even_ws, 1).is_err());

        // Non-center perimeter port connecting to another perimeter port passes at expansions=0,
        // but violates the active-center invariant at level 1 when expansions >= 1.
        let leaky_non_center = "\
Room \"T\":

TZZ
TTT
ZZZ

##.##
##.##
.....
##.##
##.##

Room \"Z\":

ZZZ
ZZZ
ZZZ

##.##
#####
.###.
#####
##.##
";
        let leaky_ws = parse_workshop(leaky_non_center).unwrap();
        assert_eq!(
            Some(solve_with_expansions(&leaky_ws, 0).unwrap()),
            reference_materialized_bfs(&leaky_ws, 0)
        );
        assert!(solve_with_expansions(&leaky_ws, 1).is_err());
    }

    #[test]
    fn rejects_invalid_inputs() {
        for bad in [
            "",
            "   \n\t\r\n  ",
            // Incomplete room (not 3 paragraphs)
            "Room \"T\":\n\nTTT\nTTT\nTTT\n",
            // Bad header
            "Room \"TT\":\n\nT\n\n###\n...\n###\n",
            "Room \"\":\n\nT\n\n###\n...\n###\n",
            "Room T:\n\nT\n\n###\n...\n###\n",
            "Room \"T\":\nextra\n\nT\n\n###\n...\n###\n",
            // Duplicate room name
            "Room \"T\":\n\nT\n\n###\n...\n###\n\nRoom \"T\":\n\nT\n\n###\n...\n###\n",
            // Missing 'T'
            "Room \"A\":\n\nA\n\n###\n...\n###\n",
            // Undefined room reference
            "Room \"T\":\n\nX\n\n###\n...\n###\n",
            // Non-square recursive grid
            "Room \"T\":\n\nTT\n\n###\n...\n###\n",
            // Non-square mundane grid
            "Room \"T\":\n\nT\n\n###\n...\n",
            // Mundane grid too small (< 3)
            "Room \"T\":\n\nT\n\n#.\n.#\n",
            // Invalid char in mundane grid
            "Room \"T\":\n\nT\n\n#.#\n.X.\n#.#\n",
            // Corner opening
            "Room \"T\":\n\nT\n\n..#\n...\n#.#\n",
            // Zero openings on a wall
            "Room \"T\":\n\nT\n\n###\n...\n#.#\n",
            // Multiple openings on a wall
            "Room \"T\":\n\nT\n\n#.#\n...\n...\n",
            // Misaligned N/S or W/E openings
            "Room \"T\":\n\nT\n\n##.##\n#...#\n....#\n#....\n##.##\n",
            "Room \"T\":\n\nT\n\n#..##\n#...#\n....#\n#...#\n###.#\n",
            // Mismatched rec_size across rooms
            "Room \"T\":\n\nT\n\n#.#\n...\n#.#\n\nRoom \"A\":\n\nAA\nAA\n\n#.#\n...\n#.#\n",
            // Mismatched mun_size across rooms
            "Room \"T\":\n\nT\n\n#.#\n...\n#.#\n\nRoom \"A\":\n\nA\n\n##.##\n##.##\n.....\n##.##\n##.##\n",
            // Mismatched opening coordinates across rooms
            "Room \"T\":\n\nT\n\n#..##\n#...#\n.....\n#...#\n#..##\n\nRoom \"A\":\n\nA\n\n##.##\n#...#\n.....\n#...#\n##.##\n",
        ] {
            assert!(
                parse_workshop(bad).is_err(),
                "expected parse error for invalid input:\n{bad}"
            );
        }
    }
}

