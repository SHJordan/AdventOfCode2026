use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const UNREACHABLE: u32 = u32::MAX;
const NO_PARENT: u32 = u32::MAX;
const MAX_PAIR_PDB_STATES: usize = 100_000;
const MAX_HIGHER_PDB_STATES: usize = 2_000_000;
const MAX_TOTAL_HIGHER_PDB_STATES: usize = 6_000_000;
const MAX_FLAT_STATES: usize = 3_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Dir {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    const fn from_u8(val: u8) -> Self {
        match val {
            0 => Self::Up,
            1 => Self::Down,
            2 => Self::Left,
            _ => Self::Right,
        }
    }

    #[cfg(test)]
    const fn from_char(c: char) -> Option<Self> {
        match c {
            'U' => Some(Self::Up),
            'D' => Some(Self::Down),
            'L' => Some(Self::Left),
            'R' => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Crystal,
    Path,
    Shelter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Region {
    rows: usize,
    cols: usize,
    tiles: Vec<Tile>,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

impl Region {
    fn index(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn neighbor_if_walkable(&self, idx: usize, dir: Dir) -> Option<usize> {
        let row = idx / self.cols;
        let col = idx % self.cols;
        let next = match dir {
            Dir::Up => row.checked_sub(1).map(|nr| self.index(nr, col)),
            Dir::Down => (row + 1 < self.rows).then(|| self.index(row + 1, col)),
            Dir::Left => col.checked_sub(1).map(|nc| self.index(row, nc)),
            Dir::Right => (col + 1 < self.cols).then(|| self.index(row, col + 1)),
        };
        next.filter(|&nidx| self.tiles[nidx] != Tile::Crystal)
    }

    fn walkable_neighbors(&self, idx: usize) -> [Option<usize>; 4] {
        Dir::ALL.map(|dir| self.neighbor_if_walkable(idx, dir))
    }

    fn step_tile(&self, idx: usize, dir: Dir) -> usize {
        self.neighbor_if_walkable(idx, dir).unwrap_or(idx)
    }
}

/// Parses blank-line-separated region maps from raw puzzle input.
fn parse_input(input: &str) -> Result<Vec<Region>, String> {
    let mut regions = Vec::new();
    let mut current_lines: Vec<(usize, &str)> = Vec::new();

    for (zero_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            if !current_lines.is_empty() {
                regions.push(parse_region(&current_lines)?);
                current_lines.clear();
            }
        } else {
            current_lines.push((zero_idx + 1, line));
        }
    }

    if !current_lines.is_empty() {
        regions.push(parse_region(&current_lines)?);
    }

    if regions.is_empty() {
        return Err("Input is empty".to_string());
    }

    Ok(regions)
}

fn parse_region(lines: &[(usize, &str)]) -> Result<Region, String> {
    let rows = lines.len();
    let cols = lines[0].1.len();
    if cols == 0 {
        return Err(format!("Line {}: region width must be non-zero", lines[0].0));
    }

    let mut tiles = Vec::with_capacity(rows * cols);
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for &(line_no, line) in lines {
        if line.len() != cols {
            return Err(format!(
                "Line {line_no}: expected {cols} characters, found {}",
                line.len()
            ));
        }
        for (col_idx, byte) in line.bytes().enumerate() {
            let idx = tiles.len();
            let tile = match byte {
                b'#' => Tile::Crystal,
                b'.' => Tile::Path,
                b'@' => {
                    robots.push(idx);
                    Tile::Path
                }
                b'S' => {
                    shelters.push(idx);
                    Tile::Shelter
                }
                _ => {
                    return Err(format!(
                        "Line {line_no}, column {}: invalid tile '{}'",
                        col_idx + 1,
                        byte as char
                    ));
                }
            };
            tiles.push(tile);
        }
    }

    Ok(Region {
        rows,
        cols,
        tiles,
        robots,
        shelters,
    })
}

struct WalkableComponent {
    tiles: Vec<usize>,
    robots: Vec<usize>,
    shelter_count: usize,
}

/// Partitions all non-crystal tiles of `region` into 4-connected components.
fn partition_components(region: &Region) -> Vec<WalkableComponent> {
    let mut is_robot = vec![false; region.tiles.len()];
    for &r in &region.robots {
        is_robot[r] = true;
    }

    let mut visited = vec![false; region.tiles.len()];
    let mut queue = VecDeque::new();
    let mut components = Vec::new();

    for start in 0..region.tiles.len() {
        if region.tiles[start] == Tile::Crystal || visited[start] {
            continue;
        }

        visited[start] = true;
        queue.push_back(start);

        let mut comp_tiles = Vec::new();
        let mut comp_robots = Vec::new();
        let mut comp_shelter_count = 0usize;

        while let Some(cur) = queue.pop_front() {
            comp_tiles.push(cur);
            if is_robot[cur] {
                comp_robots.push(cur);
            }
            if region.tiles[cur] == Tile::Shelter {
                comp_shelter_count += 1;
            }

            for next in region.walkable_neighbors(cur).into_iter().flatten() {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }

        components.push(WalkableComponent {
            tiles: comp_tiles,
            robots: comp_robots,
            shelter_count: comp_shelter_count,
        });
    }

    components
}

/// Computes the shortest path distance from every walkable tile to its nearest shelter.
fn distances_to_nearest_shelter(region: &Region) -> Vec<Option<u64>> {
    let mut dist = vec![None; region.tiles.len()];
    let mut queue = VecDeque::with_capacity(region.shelters.len());

    for &shelter in &region.shelters {
        if dist[shelter].is_none() {
            dist[shelter] = Some(0);
            queue.push_back(shelter);
        }
    }

    while let Some(cur) = queue.pop_front() {
        let next_dist = dist[cur].expect("queued node has distance") + 1;
        for next in region.walkable_neighbors(cur).into_iter().flatten() {
            if dist[next].is_none() {
                dist[next] = Some(next_dist);
                queue.push_back(next);
            }
        }
    }

    dist
}

fn heuristic_sum(positions: &[usize], dist_to_shelter: &[Option<u64>]) -> Result<u64, String> {
    let mut sum = 0u64;
    for &pos in positions {
        let d = dist_to_shelter[pos]
            .ok_or_else(|| format!("Tile index {pos} cannot reach any shelter"))?;
        sum = sum
            .checked_add(d)
            .ok_or_else(|| "Heuristic sum overflows u64".to_string())?;
    }
    Ok(sum)
}

/// Finds the minimum number of single-robot moves to place every robot in a
/// connected component onto distinct shelters using exact A* over sorted positions.
fn solve_multi_robot_component(
    region: &Region,
    comp_robots: &[usize],
    dist_to_shelter: &[Option<u64>],
) -> Result<u64, String> {
    let mut start = comp_robots.to_vec();
    start.sort_unstable();

    let h0 = heuristic_sum(&start, dist_to_shelter)?;
    let mut best_cost = HashMap::new();
    let mut heap = BinaryHeap::new();

    best_cost.insert(start.clone(), 0u64);
    heap.push(Reverse((h0, 0u64, start)));

    while let Some(Reverse((_f, g, positions))) = heap.pop() {
        if g > *best_cost.get(&positions).unwrap_or(&u64::MAX) {
            continue;
        }

        if positions
            .iter()
            .all(|&pos| region.tiles[pos] == Tile::Shelter)
        {
            return Ok(g);
        }

        let next_g = g
            .checked_add(1)
            .ok_or_else(|| "Instruction count overflows u64".to_string())?;

        for i in 0..positions.len() {
            let u = positions[i];
            for v in region.walkable_neighbors(u).into_iter().flatten() {
                if positions.binary_search(&v).is_err() {
                    let mut next = positions.clone();
                    next[i] = v;
                    next.sort_unstable();

                    if next_g < best_cost.get(&next).copied().unwrap_or(u64::MAX) {
                        let h = heuristic_sum(&next, dist_to_shelter)?;
                        let next_f = next_g
                            .checked_add(h)
                            .ok_or_else(|| "A* f-score overflows u64".to_string())?;
                        best_cost.insert(next.clone(), next_g);
                        heap.push(Reverse((next_f, next_g, next)));
                    }
                }
            }
        }
    }

    Err("No valid sequence of moves places all robots into shelters".to_string())
}

/// Computes the fewest instructions required to move every robot in `region`
/// into a distinct shelter.
fn min_instructions_region(region: &Region) -> Result<u64, String> {
    if region.robots.is_empty() {
        return Ok(0);
    }
    if region.robots.len() > region.shelters.len() {
        return Err(format!(
            "Region has {} robots but only {} shelters",
            region.robots.len(),
            region.shelters.len()
        ));
    }

    let dist_to_shelter = distances_to_nearest_shelter(region);
    let components = partition_components(region);
    let mut total_moves = 0u64;

    for comp in &components {
        let comp_moves = match comp.robots.len() {
            0 => 0,
            n if n > comp.shelter_count => {
                return Err(format!(
                    "Connected component has {n} robots but only {} shelters",
                    comp.shelter_count
                ));
            }
            1 => dist_to_shelter[comp.robots[0]]
                .ok_or_else(|| "Robot cannot reach any shelter".to_string())?,
            _ => solve_multi_robot_component(region, &comp.robots, &dist_to_shelter)?,
        };

        total_moves = total_moves
            .checked_add(comp_moves)
            .ok_or_else(|| "Region instruction count overflows u64".to_string())?;
    }

    Ok(total_moves)
}

/// Solves Day 10 Part 1 from puzzle input text.
fn part1(input: &str) -> Result<u128, String> {
    let regions = parse_input(input)?;
    let mut product = 1u128;

    for region in &regions {
        let region_min = min_instructions_region(region)?;
        product = product
            .checked_mul(u128::from(region_min))
            .ok_or_else(|| "Part 1 product overflows u128".to_string())?;
    }

    Ok(product)
}

#[derive(Default, Clone, Copy)]
struct FxBuildHasher;

struct FxHasher {
    hash: u64,
}

impl BuildHasher for FxBuildHasher {
    type Hasher = FxHasher;

    fn build_hasher(&self) -> Self::Hasher {
        FxHasher { hash: 0 }
    }
}

impl Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.hash
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.hash = self
                .hash
                .rotate_left(5)
                .wrapping_add(u64::from(b))
                .wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.write_u64(u64::from(i));
    }

    fn write_u64(&mut self, i: u64) {
        self.hash = (self.hash.rotate_left(5) ^ i).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_u128(&mut self, i: u128) {
        self.write_u64(i as u64);
        self.write_u64((i >> 64) as u64);
    }

    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64);
    }
}

#[derive(Clone, Copy, Default)]
struct SmallRev {
    len: u8,
    items: [usize; 2],
}

impl SmallRev {
    fn push(&mut self, val: usize) {
        debug_assert!((self.len as usize) < self.items.len());
        self.items[self.len as usize] = val;
        self.len += 1;
    }
}

struct RobotAutomaton {
    n: usize,
    start: usize,
    is_shelter: Vec<bool>,
    shelters: Vec<usize>,
    next: Vec<[usize; 4]>,
    prev: Vec<[SmallRev; 4]>,
}

impl RobotAutomaton {
    fn from_component(
        region: &Region,
        comp: &WalkableComponent,
        global_to_local: &mut [usize],
    ) -> Self {
        let n = comp.tiles.len();
        let mut is_shelter = vec![false; n];
        let mut shelters = Vec::with_capacity(comp.shelter_count);

        for (local_idx, &global_idx) in comp.tiles.iter().enumerate() {
            global_to_local[global_idx] = local_idx;
            if region.tiles[global_idx] == Tile::Shelter {
                is_shelter[local_idx] = true;
                shelters.push(local_idx);
            }
        }

        let start = global_to_local[comp.robots[0]];
        let mut next = vec![[0usize; 4]; n];
        let mut prev = vec![[SmallRev::default(); 4]; n];

        for (u, &global_u) in comp.tiles.iter().enumerate() {
            for (d_idx, &dir) in Dir::ALL.iter().enumerate() {
                let global_v = region.step_tile(global_u, dir);
                let v = global_to_local[global_v];
                next[u][d_idx] = v;
                prev[v][d_idx].push(u);
            }
        }

        for &global_idx in &comp.tiles {
            global_to_local[global_idx] = usize::MAX;
        }

        Self {
            n,
            start,
            is_shelter,
            shelters,
            next,
            prev,
        }
    }

    fn single_distances(&self) -> Vec<u32> {
        let mut dist = vec![UNREACHABLE; self.n];
        let mut queue = VecDeque::with_capacity(self.shelters.len());
        for &s in &self.shelters {
            dist[s] = 0;
            queue.push_back(s);
        }
        while let Some(v) = queue.pop_front() {
            let next_d = dist[v] + 1;
            for d_idx in 0..4 {
                let rev = &self.prev[v][d_idx];
                for i in 0..usize::from(rev.len) {
                    let u = rev.items[i];
                    if dist[u] == UNREACHABLE {
                        dist[u] = next_d;
                        queue.push_back(u);
                    }
                }
            }
        }
        dist
    }
}

struct SubsetPdb {
    robots: Vec<usize>,
    strides: Vec<usize>,
    dist: Vec<u32>,
}

impl SubsetPdb {
    fn build(automata: &[RobotAutomaton], robots: Vec<usize>) -> Result<Self, String> {
        if robots.is_empty() {
            return Err("SubsetPdb requires at least one robot".to_string());
        }

        let m = robots.len();
        let mut strides = Vec::with_capacity(m);
        let mut total = 1usize;
        for &r in &robots {
            strides.push(total);
            total = total
                .checked_mul(automata[r].n)
                .ok_or_else(|| "SubsetPdb size overflows usize".to_string())?;
        }

        let mut dist = vec![UNREACHABLE; total];
        let mut queue = VecDeque::new();
        Self::seed_goals(0, 0, &robots, &strides, automata, &mut dist, &mut queue);

        let mut coords = vec![0usize; m];
        while let Some(cur_idx) = queue.pop_front() {
            let next_d = dist[cur_idx] + 1;
            let mut rem = cur_idx;
            for j in 0..(m - 1) {
                let n = automata[robots[j]].n;
                coords[j] = rem % n;
                rem /= n;
            }
            coords[m - 1] = rem;

            for dir_idx in 0..4 {
                let mut possible = true;
                for j in 0..m {
                    if automata[robots[j]].prev[coords[j]][dir_idx].len == 0 {
                        possible = false;
                        break;
                    }
                }
                if !possible {
                    continue;
                }

                Self::relax_predecessors(
                    0,
                    0,
                    next_d,
                    dir_idx,
                    &robots,
                    &strides,
                    &coords,
                    automata,
                    &mut dist,
                    &mut queue,
                );
            }
        }

        Ok(Self {
            robots,
            strides,
            dist,
        })
    }

    fn seed_goals(
        depth: usize,
        acc_idx: usize,
        robots: &[usize],
        strides: &[usize],
        automata: &[RobotAutomaton],
        dist: &mut [u32],
        queue: &mut VecDeque<usize>,
    ) {
        if depth == robots.len() {
            if dist[acc_idx] == UNREACHABLE {
                dist[acc_idx] = 0;
                queue.push_back(acc_idx);
            }
            return;
        }
        let stride = strides[depth];
        for &s in &automata[robots[depth]].shelters {
            Self::seed_goals(
                depth + 1,
                acc_idx + s * stride,
                robots,
                strides,
                automata,
                dist,
                queue,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn relax_predecessors(
        depth: usize,
        acc_idx: usize,
        next_d: u32,
        dir_idx: usize,
        robots: &[usize],
        strides: &[usize],
        coords: &[usize],
        automata: &[RobotAutomaton],
        dist: &mut [u32],
        queue: &mut VecDeque<usize>,
    ) {
        if depth == robots.len() {
            if dist[acc_idx] == UNREACHABLE {
                dist[acc_idx] = next_d;
                queue.push_back(acc_idx);
            }
            return;
        }
        let rev = &automata[robots[depth]].prev[coords[depth]][dir_idx];
        let stride = strides[depth];
        for i in 0..usize::from(rev.len) {
            let u = rev.items[i];
            Self::relax_predecessors(
                depth + 1,
                acc_idx + u * stride,
                next_d,
                dir_idx,
                robots,
                strides,
                coords,
                automata,
                dist,
                queue,
            );
        }
    }

    fn lookup(&self, positions: &[usize]) -> u32 {
        let mut idx = 0usize;
        for (&r, &stride) in self.robots.iter().zip(&self.strides) {
            idx += positions[r] * stride;
        }
        self.dist[idx]
    }

    fn start_dist(&self, automata: &[RobotAutomaton]) -> u32 {
        let mut idx = 0usize;
        for (&r, &stride) in self.robots.iter().zip(&self.strides) {
            idx += automata[r].start * stride;
        }
        self.dist[idx]
    }

    fn extract_optimal_word(
        &self,
        automata: &[RobotAutomaton],
        single_dists: &[Vec<u32>],
    ) -> Result<Vec<Dir>, String> {
        let k = automata.len();
        let mut pos: Vec<usize> = automata.iter().map(|a| a.start).collect();
        let mut cur_d = self.lookup(&pos);
        if cur_d == UNREACHABLE {
            return Err("Subset PDB start state is unreachable".to_string());
        }

        let mut word = Vec::with_capacity(cur_d as usize);
        let mut next_pos = vec![0usize; k];

        while cur_d > 0 {
            let mut best_choice: Option<(u32, u64, Dir, Vec<usize>)> = None;

            for (d_idx, &dir) in Dir::ALL.iter().enumerate() {
                for r in 0..k {
                    next_pos[r] = automata[r].next[pos[r]][d_idx];
                }
                if self.lookup(&next_pos) != cur_d - 1 {
                    continue;
                }

                let mut max_single = 0u32;
                let mut sum_single = 0u64;
                for r in 0..k {
                    let sd = single_dists[r][next_pos[r]];
                    if sd > max_single {
                        max_single = sd;
                    }
                    sum_single += u64::from(sd);
                }

                let replace = match &best_choice {
                    None => true,
                    Some((best_max, best_sum, ..)) => {
                        (max_single, sum_single) < (*best_max, *best_sum)
                    }
                };
                if replace {
                    best_choice = Some((max_single, sum_single, dir, next_pos.clone()));
                }
            }

            let (_, _, dir, chosen_next) = best_choice.ok_or_else(|| {
                "Failed to extract descending step from subset PDB".to_string()
            })?;
            pos = chosen_next;
            word.push(dir);
            cur_d -= 1;
        }

        Ok(word)
    }
}

fn is_sorted_subset(sub: &[usize], sup: &[usize]) -> bool {
    if sub.len() > sup.len() {
        return false;
    }
    let mut j = 0usize;
    for &x in sub {
        while j < sup.len() && sup[j] < x {
            j += 1;
        }
        if j == sup.len() || sup[j] != x {
            return false;
        }
        j += 1;
    }
    true
}

struct BucketQueue<T> {
    buckets: Vec<Vec<T>>,
    min_f: usize,
    len: usize,
}

impl<T> BucketQueue<T> {
    fn new() -> Self {
        Self {
            buckets: Vec::new(),
            min_f: 0,
            len: 0,
        }
    }

    fn push(&mut self, f: usize, item: T) {
        if f >= self.buckets.len() {
            self.buckets.resize_with(f + 1, Vec::new);
        }
        self.buckets[f].push(item);
        if f < self.min_f {
            self.min_f = f;
        }
        self.len += 1;
    }

    fn pop(&mut self) -> Option<(usize, T)> {
        if self.len == 0 {
            return None;
        }
        while self.min_f < self.buckets.len() {
            if let Some(item) = self.buckets[self.min_f].pop() {
                self.len -= 1;
                return Some((self.min_f, item));
            }
            self.min_f += 1;
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BroadcastSolution {
    steps: u64,
    sequence: Vec<Dir>,
}

fn simulate_automata(automata: &[RobotAutomaton], word: &[Dir]) -> Vec<usize> {
    let mut pos: Vec<usize> = automata.iter().map(|a| a.start).collect();
    for &dir in word {
        let d_idx = dir as usize;
        for (r, auto) in automata.iter().enumerate() {
            pos[r] = auto.next[pos[r]][d_idx];
        }
    }
    pos
}

fn eval_independent_h(
    pos: &[usize],
    active_pdbs: &[&SubsetPdb],
    uncovered_singles: &[usize],
    single_dists: &[Vec<u32>],
) -> Option<u32> {
    let mut h = 0u32;
    for pdb in active_pdbs {
        let d = pdb.lookup(pos);
        if d == UNREACHABLE {
            return None;
        }
        if d > h {
            h = d;
        }
    }
    for &r in uncovered_singles {
        let d = single_dists[r][pos[r]];
        if d == UNREACHABLE {
            return None;
        }
        if d > h {
            h = d;
        }
    }
    Some(h)
}

fn astar_flat_independent(
    automata: &[RobotAutomaton],
    total_states: usize,
    active_pdbs: &[&SubsetPdb],
    uncovered_singles: &[usize],
    single_dists: &[Vec<u32>],
) -> Result<BroadcastSolution, String> {
    let k = automata.len();
    let mut strides = Vec::with_capacity(k);
    let mut stride = 1usize;
    let mut start_idx = 0usize;
    let mut start_pos = Vec::with_capacity(k);

    for auto in automata {
        strides.push(stride);
        start_idx += auto.start * stride;
        start_pos.push(auto.start);
        stride *= auto.n;
    }

    let h0 = eval_independent_h(&start_pos, active_pdbs, uncovered_singles, single_dists)
        .ok_or_else(|| "Broadcast start state cannot reach shelters".to_string())?;

    let mut g_table = vec![UNREACHABLE; total_states];
    let mut parent = vec![NO_PARENT; total_states];
    let mut queue = BucketQueue::new();

    g_table[start_idx] = 0;
    queue.push(h0 as usize, (0u32, start_idx));

    let mut cur_pos = vec![0usize; k];
    let mut next_pos = vec![0usize; k];

    while let Some((_f, (g, idx))) = queue.pop() {
        if g != g_table[idx] {
            continue;
        }

        let mut rem = idx;
        for r in 0..(k - 1) {
            let n = automata[r].n;
            cur_pos[r] = rem % n;
            rem /= n;
        }
        cur_pos[k - 1] = rem;

        if cur_pos
            .iter()
            .enumerate()
            .all(|(r, &u)| automata[r].is_shelter[u])
        {
            let mut sequence = Vec::with_capacity(g as usize);
            let mut walk = idx;
            while walk != start_idx {
                let packed = parent[walk];
                sequence.push(Dir::from_u8((packed & 3) as u8));
                walk = (packed >> 2) as usize;
            }
            sequence.reverse();
            return Ok(BroadcastSolution {
                steps: u64::from(g),
                sequence,
            });
        }

        let next_g = g + 1;
        for d_idx in 0..4 {
            let mut next_idx = 0usize;
            for r in 0..k {
                let v = automata[r].next[cur_pos[r]][d_idx];
                next_pos[r] = v;
                next_idx += v * strides[r];
            }
            if next_idx == idx || next_g >= g_table[next_idx] {
                continue;
            }
            let Some(h) =
                eval_independent_h(&next_pos, active_pdbs, uncovered_singles, single_dists)
            else {
                continue;
            };
            g_table[next_idx] = next_g;
            parent[next_idx] = ((idx as u32) << 2) | (d_idx as u32);
            queue.push((next_g + h) as usize, (next_g, next_idx));
        }
    }

    Err("No broadcast instruction sequence places all robots into shelters".to_string())
}

fn astar_packed_u128_independent(
    automata: &[RobotAutomaton],
    bit_offsets: &[u32],
    bit_masks: &[u128],
    active_pdbs: &[&SubsetPdb],
    uncovered_singles: &[usize],
    single_dists: &[Vec<u32>],
) -> Result<BroadcastSolution, String> {
    let k = automata.len();
    let mut start_key = 0u128;
    let mut start_pos = Vec::with_capacity(k);
    for (r, auto) in automata.iter().enumerate() {
        start_key |= (auto.start as u128) << bit_offsets[r];
        start_pos.push(auto.start);
    }

    let h0 = eval_independent_h(&start_pos, active_pdbs, uncovered_singles, single_dists)
        .ok_or_else(|| "Broadcast start state cannot reach shelters".to_string())?;

    let mut best: HashMap<u128, (u32, u128, u8), FxBuildHasher> =
        HashMap::with_hasher(FxBuildHasher);
    let mut queue = BucketQueue::new();

    best.insert(start_key, (0, 0, 0));
    queue.push(h0 as usize, (0u32, start_key));

    let mut cur_pos = vec![0usize; k];
    let mut next_pos = vec![0usize; k];

    while let Some((_f, (g, key))) = queue.pop() {
        if best.get(&key).is_none_or(|&(best_g, ..)| g != best_g) {
            continue;
        }

        for r in 0..k {
            cur_pos[r] = ((key >> bit_offsets[r]) & bit_masks[r]) as usize;
        }

        if cur_pos
            .iter()
            .enumerate()
            .all(|(r, &u)| automata[r].is_shelter[u])
        {
            let mut sequence = Vec::with_capacity(g as usize);
            let mut walk = key;
            while walk != start_key {
                let (_, prev_key, dir_byte) = best[&walk];
                sequence.push(Dir::from_u8(dir_byte));
                walk = prev_key;
            }
            sequence.reverse();
            return Ok(BroadcastSolution {
                steps: u64::from(g),
                sequence,
            });
        }

        let next_g = g + 1;
        for d_idx in 0..4 {
            let mut next_key = 0u128;
            for r in 0..k {
                let v = automata[r].next[cur_pos[r]][d_idx];
                next_pos[r] = v;
                next_key |= (v as u128) << bit_offsets[r];
            }
            if next_key == key {
                continue;
            }
            if best
                .get(&next_key)
                .is_some_and(|&(prev_g, ..)| next_g >= prev_g)
            {
                continue;
            }
            let Some(h) =
                eval_independent_h(&next_pos, active_pdbs, uncovered_singles, single_dists)
            else {
                continue;
            };
            best.insert(next_key, (next_g, key, d_idx as u8));
            queue.push((next_g + h) as usize, (next_g, next_key));
        }
    }

    Err("No broadcast instruction sequence places all robots into shelters".to_string())
}

fn astar_vec_independent(
    automata: &[RobotAutomaton],
    active_pdbs: &[&SubsetPdb],
    uncovered_singles: &[usize],
    single_dists: &[Vec<u32>],
) -> Result<BroadcastSolution, String> {
    let k = automata.len();
    let start_pos: Vec<usize> = automata.iter().map(|a| a.start).collect();
    let h0 = eval_independent_h(&start_pos, active_pdbs, uncovered_singles, single_dists)
        .ok_or_else(|| "Broadcast start state cannot reach shelters".to_string())?;

    let mut best: HashMap<Vec<usize>, (u32, Option<(Vec<usize>, Dir)>), FxBuildHasher> =
        HashMap::with_hasher(FxBuildHasher);
    let mut queue = BucketQueue::new();

    best.insert(start_pos.clone(), (0, None));
    queue.push(h0 as usize, (0u32, start_pos));

    while let Some((_f, (g, cur_pos))) = queue.pop() {
        if best.get(&cur_pos).is_none_or(|(best_g, _)| g != *best_g) {
            continue;
        }

        if cur_pos
            .iter()
            .enumerate()
            .all(|(r, &u)| automata[r].is_shelter[u])
        {
            let mut sequence = Vec::with_capacity(g as usize);
            let mut walk = cur_pos;
            while let Some((prev, dir)) = best.get(&walk).and_then(|(_, parent)| parent.clone()) {
                sequence.push(dir);
                walk = prev;
            }
            sequence.reverse();
            return Ok(BroadcastSolution {
                steps: u64::from(g),
                sequence,
            });
        }

        let next_g = g + 1;
        for (d_idx, &dir) in Dir::ALL.iter().enumerate() {
            let mut next_pos = Vec::with_capacity(k);
            for r in 0..k {
                next_pos.push(automata[r].next[cur_pos[r]][d_idx]);
            }
            if next_pos == cur_pos {
                continue;
            }
            if best
                .get(&next_pos)
                .is_some_and(|(prev_g, _)| next_g >= *prev_g)
            {
                continue;
            }
            let Some(h) =
                eval_independent_h(&next_pos, active_pdbs, uncovered_singles, single_dists)
            else {
                continue;
            };
            best.insert(next_pos.clone(), (next_g, Some((cur_pos.clone(), dir))));
            queue.push((next_g + h) as usize, (next_g, next_pos));
        }
    }

    Err("No broadcast instruction sequence places all robots into shelters".to_string())
}

#[derive(Clone, Copy)]
enum PdbRef {
    Pair(usize),
    Higher(usize),
}

/// Solves broadcast mode for a region whose connected components contain at most
/// one robot each using CEGAR subset pattern databases and exact bucketed A*.
fn solve_independent_broadcast(
    region: &Region,
    components: &[WalkableComponent],
) -> Result<BroadcastSolution, String> {
    let mut global_to_local = vec![usize::MAX; region.tiles.len()];
    let mut automata = Vec::new();
    for comp in components {
        if comp.robots.len() == 1 {
            automata.push(RobotAutomaton::from_component(
                region,
                comp,
                &mut global_to_local,
            ));
        }
    }

    let k = automata.len();
    if k == 0 {
        return Ok(BroadcastSolution {
            steps: 0,
            sequence: Vec::new(),
        });
    }

    // Phase A: 1-robot exact distances.
    let single_dists: Vec<Vec<u32>> = automata.iter().map(RobotAutomaton::single_distances).collect();
    for (r, dists) in single_dists.iter().enumerate() {
        if dists[automata[r].start] == UNREACHABLE {
            return Err("Robot cannot reach any shelter".to_string());
        }
    }

    if k == 1 {
        let pdb = SubsetPdb::build(&automata, vec![0])?;
        let sequence = pdb.extract_optimal_word(&automata, &single_dists)?;
        return Ok(BroadcastSolution {
            steps: u64::try_from(sequence.len()).unwrap(),
            sequence,
        });
    }

    // Phase B: Pairwise 2-robot exact PDBs within budget.
    let mut pair_pdbs = Vec::new();
    let mut pair_dist = vec![vec![None; k]; k];
    let mut pair_pdb_idx = vec![vec![None; k]; k];

    for i in 0..k {
        for j in (i + 1)..k {
            if let Some(prod) = automata[i].n.checked_mul(automata[j].n)
                && prod <= MAX_PAIR_PDB_STATES
            {
                let pdb = SubsetPdb::build(&automata, vec![i, j])?;
                let d = pdb.start_dist(&automata);
                if d == UNREACHABLE {
                    return Err(format!(
                        "Robots {i} and {j} cannot simultaneously occupy shelters"
                    ));
                }
                let idx = pair_pdbs.len();
                pair_dist[i][j] = Some(d);
                pair_dist[j][i] = Some(d);
                pair_pdb_idx[i][j] = Some(idx);
                pair_pdb_idx[j][i] = Some(idx);
                pair_pdbs.push(pdb);
            }
        }
    }

    if k == 2
        && let Some(idx) = pair_pdb_idx[0][1]
    {
        let sequence = pair_pdbs[idx].extract_optimal_word(&automata, &single_dists)?;
        return Ok(BroadcastSolution {
            steps: u64::try_from(sequence.len()).unwrap(),
            sequence,
        });
    }

    // Phase C: CEGAR conflict-driven subset PDB growing for k >= 3.
    let mut higher_pdbs: Vec<SubsetPdb> = Vec::new();
    let mut total_higher_states = 0usize;

    if k >= 3 {
        let mut prev_failed: Vec<usize> = Vec::new();
        let mut prev_end_pos: Vec<usize> = Vec::new();

        for round in 0..3 {
            if total_higher_states >= MAX_TOTAL_HIGHER_PDB_STATES {
                break;
            }

            let mut subset: Vec<usize>;
            let mut cur_ref: PdbRef;

            if round == 0 {
                let best_pair = (0..k)
                    .flat_map(|i| ((i + 1)..k).map(move |j| (i, j)))
                    .filter_map(|(i, j)| pair_dist[i][j].map(|d| (d, i, j)))
                    .max();

                if let Some((_, i, j)) = best_pair {
                    subset = vec![i, j];
                    cur_ref = PdbRef::Pair(pair_pdb_idx[i][j].unwrap());
                } else {
                    let hardest = (0..k)
                        .max_by_key(|&r| single_dists[r][automata[r].start])
                        .unwrap();
                    subset = vec![hardest];
                    let pdb = SubsetPdb::build(&automata, subset.clone())?;
                    total_higher_states += pdb.dist.len();
                    higher_pdbs.push(pdb);
                    cur_ref = PdbRef::Higher(higher_pdbs.len() - 1);
                }
            } else {
                if prev_failed.is_empty() {
                    break;
                }
                let hardest_failed = *prev_failed
                    .iter()
                    .max_by_key(|&&r| single_dists[r][prev_end_pos[r]])
                    .unwrap();
                let partner = (0..k)
                    .filter(|&r| r != hardest_failed)
                    .max_by_key(|&r| {
                        (
                            pair_dist[hardest_failed][r].unwrap_or(0),
                            single_dists[r][automata[r].start],
                        )
                    })
                    .unwrap();
                let (a, b) = if hardest_failed < partner {
                    (hardest_failed, partner)
                } else {
                    (partner, hardest_failed)
                };
                subset = vec![a, b];
                if let Some(pidx) = pair_pdb_idx[a][b] {
                    cur_ref = PdbRef::Pair(pidx);
                } else {
                    let seed = vec![hardest_failed];
                    let pdb = SubsetPdb::build(&automata, seed.clone())?;
                    if total_higher_states + pdb.dist.len() > MAX_TOTAL_HIGHER_PDB_STATES {
                        break;
                    }
                    subset = seed;
                    total_higher_states += pdb.dist.len();
                    higher_pdbs.push(pdb);
                    cur_ref = PdbRef::Higher(higher_pdbs.len() - 1);
                }
            }

            loop {
                let pdb = match cur_ref {
                    PdbRef::Pair(idx) => &pair_pdbs[idx],
                    PdbRef::Higher(idx) => &higher_pdbs[idx],
                };
                let word = pdb.extract_optimal_word(&automata, &single_dists)?;
                let end_pos = simulate_automata(&automata, &word);
                let failed: Vec<usize> = (0..k)
                    .filter(|&r| !automata[r].is_shelter[end_pos[r]])
                    .collect();

                if failed.is_empty() {
                    return Ok(BroadcastSolution {
                        steps: u64::try_from(word.len()).unwrap(),
                        sequence: word,
                    });
                }

                prev_failed = failed.clone();
                prev_end_pos = end_pos.clone();

                let Some(&next_r) = failed.iter().max_by_key(|&&r| {
                    let max_pair = subset
                        .iter()
                        .filter_map(|&a| pair_dist[a][r])
                        .max()
                        .unwrap_or(0);
                    (max_pair, single_dists[r][end_pos[r]])
                }) else {
                    break;
                };

                let cur_states = pdb.dist.len();
                let Some(new_states) = cur_states.checked_mul(automata[next_r].n) else {
                    break;
                };
                if new_states > MAX_HIGHER_PDB_STATES
                    || total_higher_states + new_states > MAX_TOTAL_HIGHER_PDB_STATES
                {
                    break;
                }

                let mut candidate = subset.clone();
                candidate.push(next_r);
                candidate.sort_unstable();

                if higher_pdbs
                    .iter()
                    .any(|existing| is_sorted_subset(&candidate, &existing.robots))
                {
                    break;
                }

                let new_pdb = SubsetPdb::build(&automata, candidate.clone())?;
                if new_pdb.start_dist(&automata) == UNREACHABLE {
                    return Err("Robots cannot simultaneously occupy shelters".to_string());
                }

                total_higher_states += new_pdb.dist.len();
                subset = candidate;
                higher_pdbs.push(new_pdb);
                cur_ref = PdbRef::Higher(higher_pdbs.len() - 1);
            }
        }
    }

    // Phase D: Keep non-subsumed PDBs and track any uncovered single robots.
    let mut all_pdbs: Vec<&SubsetPdb> = Vec::with_capacity(pair_pdbs.len() + higher_pdbs.len());
    all_pdbs.extend(pair_pdbs.iter());
    all_pdbs.extend(higher_pdbs.iter());

    let mut active_pdbs: Vec<&SubsetPdb> = Vec::new();
    for (i, pdb) in all_pdbs.iter().enumerate() {
        let subsumed = all_pdbs.iter().enumerate().any(|(j, other)| {
            j != i
                && (other.robots.len() > pdb.robots.len()
                    || (other.robots.len() == pdb.robots.len() && j < i))
                && is_sorted_subset(&pdb.robots, &other.robots)
        });
        if !subsumed {
            active_pdbs.push(*pdb);
        }
    }

    let mut covered = vec![false; k];
    for pdb in &active_pdbs {
        for &r in &pdb.robots {
            covered[r] = true;
        }
    }
    let uncovered_singles: Vec<usize> = (0..k).filter(|&r| !covered[r]).collect();

    // Phase E: Exact bucketed A* using the best memory representation.
    let mut total_states = Some(1usize);
    for auto in &automata {
        total_states = total_states.and_then(|acc| acc.checked_mul(auto.n));
    }

    if let Some(total) = total_states
        && total <= MAX_FLAT_STATES
    {
        return astar_flat_independent(
            &automata,
            total,
            &active_pdbs,
            &uncovered_singles,
            &single_dists,
        );
    }

    let mut bit_offsets = Vec::with_capacity(k);
    let mut bit_masks = Vec::with_capacity(k);
    let mut total_bits = 0u32;
    for auto in &automata {
        let bits = if auto.n <= 1 {
            0
        } else {
            usize::BITS - (auto.n - 1).leading_zeros()
        };
        bit_offsets.push(total_bits);
        bit_masks.push(if bits == 0 { 0 } else { (1u128 << bits) - 1 });
        total_bits += bits;
    }

    if total_bits <= 128 {
        return astar_packed_u128_independent(
            &automata,
            &bit_offsets,
            &bit_masks,
            &active_pdbs,
            &uncovered_singles,
            &single_dists,
        );
    }

    astar_vec_independent(&automata, &active_pdbs, &uncovered_singles, &single_dists)
}

fn broadcast_step_general(region: &Region, positions: &[usize], dir: Dir) -> Vec<usize> {
    let mut next = positions.to_vec();
    let reverse_order = matches!(dir, Dir::Down | Dir::Right);

    if reverse_order {
        for i in (0..next.len()).rev() {
            let target = region.step_tile(positions[i], dir);
            if target != positions[i] && !next.contains(&target) {
                next[i] = target;
            }
        }
    } else {
        for i in 0..next.len() {
            let target = region.step_tile(positions[i], dir);
            if target != positions[i] && !next.contains(&target) {
                next[i] = target;
            }
        }
    }

    next.sort_unstable();
    next
}

/// General exact broadcast solver for regions where at least one connected
/// component contains multiple robots that can collide or block each other.
fn solve_general_broadcast(region: &Region) -> Result<BroadcastSolution, String> {
    let dist_to_shelter = distances_to_nearest_shelter(region);
    let mut start = region.robots.clone();
    start.sort_unstable();

    let mut h0 = 0u32;
    for &p in &start {
        let d = dist_to_shelter[p]
            .ok_or_else(|| "Robot cannot reach any shelter".to_string())?;
        let d32 = u32::try_from(d).map_err(|_| "Distance overflows u32".to_string())?;
        if d32 > h0 {
            h0 = d32;
        }
    }

    let mut best: HashMap<Vec<usize>, (u32, Option<(Vec<usize>, Dir)>), FxBuildHasher> =
        HashMap::with_hasher(FxBuildHasher);
    let mut queue = BucketQueue::new();
    best.insert(start.clone(), (0, None));
    queue.push(h0 as usize, (0u32, start));

    while let Some((_f, (g, positions))) = queue.pop() {
        if best
            .get(&positions)
            .is_none_or(|(best_g, _)| g != *best_g)
        {
            continue;
        }

        if positions
            .iter()
            .all(|&pos| region.tiles[pos] == Tile::Shelter)
        {
            let mut sequence = Vec::with_capacity(g as usize);
            let mut walk = positions;
            while let Some((prev, dir)) = best.get(&walk).and_then(|(_, parent)| parent.clone()) {
                sequence.push(dir);
                walk = prev;
            }
            sequence.reverse();
            return Ok(BroadcastSolution {
                steps: u64::from(g),
                sequence,
            });
        }

        let next_g = g + 1;
        for &dir in &Dir::ALL {
            let next = broadcast_step_general(region, &positions, dir);
            if next == positions {
                continue;
            }
            if best.get(&next).is_some_and(|(prev_g, _)| next_g >= *prev_g) {
                continue;
            }

            let mut h = 0u32;
            let mut reachable = true;
            for &p in &next {
                let Some(d) = dist_to_shelter[p] else {
                    reachable = false;
                    break;
                };
                let d32 = u32::try_from(d).map_err(|_| "Distance overflows u32".to_string())?;
                if d32 > h {
                    h = d32;
                }
            }
            if !reachable {
                continue;
            }

            best.insert(next.clone(), (next_g, Some((positions.clone(), dir))));
            queue.push((next_g + h) as usize, (next_g, next));
        }
    }

    Err("No broadcast instruction sequence places all robots into shelters".to_string())
}

fn solve_broadcast_region(region: &Region) -> Result<BroadcastSolution, String> {
    if region.robots.is_empty() {
        return Ok(BroadcastSolution {
            steps: 0,
            sequence: Vec::new(),
        });
    }
    if region.robots.len() > region.shelters.len() {
        return Err(format!(
            "Region has {} robots but only {} shelters",
            region.robots.len(),
            region.shelters.len()
        ));
    }

    let components = partition_components(region);
    for comp in &components {
        if comp.robots.len() > comp.shelter_count {
            return Err(format!(
                "Connected component has {} robots but only {} shelters",
                comp.robots.len(),
                comp.shelter_count
            ));
        }
    }

    if components.iter().all(|comp| comp.robots.len() <= 1) {
        solve_independent_broadcast(region, &components)
    } else {
        solve_general_broadcast(region)
    }
}

/// Computes the fewest broadcast instructions required to place every robot in
/// `region` onto distinct shelters simultaneously.
fn min_broadcast_instructions_region(region: &Region) -> Result<u64, String> {
    Ok(solve_broadcast_region(region)?.steps)
}

/// Solves Day 10 Part 2 from puzzle input text.
fn part2(input: &str) -> Result<u128, String> {
    let regions = parse_input(input)?;
    let mut product = 1u128;

    for region in &regions {
        let region_min = min_broadcast_instructions_region(region)?;
        product = product
            .checked_mul(u128::from(region_min))
            .ok_or_else(|| "Part 2 product overflows u128".to_string())?;
    }

    Ok(product)
}

/// Resolves `day10/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day10/`.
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
    use std::collections::HashSet;

    const STATEMENT_EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    fn are_orthogonal_neighbors(cols: usize, a: usize, b: usize) -> bool {
        let ar = a / cols;
        let ac = a % cols;
        let br = b / cols;
        let bc = b % cols;
        ar.abs_diff(br) + ac.abs_diff(bc) == 1
    }

    /// Independent unguided reference solver for Part 1:
    /// - For single-robot components: forward BFS from the robot to the nearest
    ///   shelter with parent reconstruction and step-by-step path verification.
    /// - For multi-robot components: unguided BFS over occupied-position states
    ///   with full move sequence simulation.
    fn reference_min_instructions_region(region: &Region) -> Result<u64, String> {
        let mut is_robot = vec![false; region.tiles.len()];
        for &r in &region.robots {
            is_robot[r] = true;
        }

        let mut visited = vec![false; region.tiles.len()];
        let mut total = 0u64;

        for start in 0..region.tiles.len() {
            if region.tiles[start] == Tile::Crystal || visited[start] {
                continue;
            }
            visited[start] = true;
            let mut q = VecDeque::from([start]);
            let mut comp_robots = Vec::new();
            let mut comp_shelters = 0usize;

            while let Some(cur) = q.pop_front() {
                if is_robot[cur] {
                    comp_robots.push(cur);
                }
                if region.tiles[cur] == Tile::Shelter {
                    comp_shelters += 1;
                }
                for next in region.walkable_neighbors(cur).into_iter().flatten() {
                    if !visited[next] {
                        visited[next] = true;
                        q.push_back(next);
                    }
                }
            }

            if comp_robots.is_empty() {
                continue;
            }
            if comp_robots.len() > comp_shelters {
                return Err("More robots than shelters in component".to_string());
            }

            if comp_robots.len() == 1 {
                let start_robot = comp_robots[0];
                let mut parent = vec![None; region.tiles.len()];
                let mut seen = vec![false; region.tiles.len()];
                seen[start_robot] = true;
                let mut bfs = VecDeque::from([start_robot]);
                let mut goal = None;

                while let Some(cur) = bfs.pop_front() {
                    if region.tiles[cur] == Tile::Shelter {
                        goal = Some(cur);
                        break;
                    }
                    for next in region.walkable_neighbors(cur).into_iter().flatten() {
                        if !seen[next] {
                            seen[next] = true;
                            parent[next] = Some(cur);
                            bfs.push_back(next);
                        }
                    }
                }

                let target = goal.ok_or_else(|| "No reachable shelter".to_string())?;
                let mut path = Vec::new();
                let mut cur = target;
                while cur != start_robot {
                    path.push(cur);
                    cur = parent[cur].expect("parent exists on BFS tree");
                }
                path.push(start_robot);
                path.reverse();

                for win in path.windows(2) {
                    assert!(are_orthogonal_neighbors(region.cols, win[0], win[1]));
                    assert_ne!(region.tiles[win[1]], Tile::Crystal);
                }
                assert_eq!(region.tiles[*path.last().unwrap()], Tile::Shelter);

                total += u64::try_from(path.len() - 1).unwrap();
            } else {
                let mut init = comp_robots;
                init.sort_unstable();

                let mut seen = HashSet::new();
                let mut parent: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
                let mut bfs = VecDeque::new();
                seen.insert(init.clone());
                bfs.push_back(init.clone());

                let mut goal_state = None;
                while let Some(state) = bfs.pop_front() {
                    if state.iter().all(|&p| region.tiles[p] == Tile::Shelter) {
                        goal_state = Some(state);
                        break;
                    }

                    for i in 0..state.len() {
                        for next_pos in region.walkable_neighbors(state[i]).into_iter().flatten() {
                            if state.binary_search(&next_pos).is_err() {
                                let mut next_state = state.clone();
                                next_state[i] = next_pos;
                                next_state.sort_unstable();
                                if seen.insert(next_state.clone()) {
                                    parent.insert(next_state.clone(), state.clone());
                                    bfs.push_back(next_state);
                                }
                            }
                        }
                    }
                }

                let mut cur = goal_state.ok_or_else(|| "No multi-robot solution".to_string())?;
                let mut steps = 0u64;
                while cur != init {
                    let prev = parent[&cur].clone();
                    let prev_set: HashSet<usize> = prev.iter().copied().collect();
                    let cur_set: HashSet<usize> = cur.iter().copied().collect();
                    assert_eq!(prev_set.len(), init.len());
                    assert_eq!(cur_set.len(), init.len());
                    let moved_from: Vec<usize> = prev_set.difference(&cur_set).copied().collect();
                    let moved_to: Vec<usize> = cur_set.difference(&prev_set).copied().collect();
                    assert_eq!(moved_from.len(), 1);
                    assert_eq!(moved_to.len(), 1);
                    assert!(are_orthogonal_neighbors(
                        region.cols,
                        moved_from[0],
                        moved_to[0]
                    ));
                    assert_ne!(region.tiles[moved_to[0]], Tile::Crystal);
                    cur = prev;
                    steps += 1;
                }
                total += steps;
            }
        }

        Ok(total)
    }

    fn reference_part1(input: &str) -> Result<u128, String> {
        let regions = parse_input(input)?;
        let mut prod = 1u128;
        for region in &regions {
            prod = prod
                .checked_mul(u128::from(reference_min_instructions_region(region)?))
                .ok_or_else(|| "Overflow".to_string())?;
        }
        Ok(prod)
    }

    fn parse_dir_string(s: &str) -> Vec<Dir> {
        s.chars()
            .map(|c| Dir::from_char(c).expect("valid U/D/L/R direction"))
            .collect()
    }

    /// Independent raw-grid broadcast simulator with collision checking at every step.
    fn simulate_broadcast_sequence(region: &Region, seq: &[Dir]) -> Vec<usize> {
        let mut positions = region.robots.clone();
        positions.sort_unstable();

        for &dir in seq {
            let (dr, dc): (isize, isize) = match dir {
                Dir::Up => (-1, 0),
                Dir::Down => (1, 0),
                Dir::Left => (0, -1),
                Dir::Right => (0, 1),
            };

            let mut order: Vec<usize> = (0..positions.len()).collect();
            order.sort_by_key(|&i| {
                let r = (positions[i] / region.cols) as isize;
                let c = (positions[i] % region.cols) as isize;
                -(r * dr + c * dc)
            });

            let mut occupied: HashSet<usize> = positions.iter().copied().collect();
            assert_eq!(occupied.len(), positions.len(), "overlapping robots before step");

            for i in order {
                let p = positions[i];
                let r = (p / region.cols) as isize + dr;
                let c = (p % region.cols) as isize + dc;
                if r >= 0 && r < region.rows as isize && c >= 0 && c < region.cols as isize {
                    let target = (r as usize) * region.cols + (c as usize);
                    if region.tiles[target] != Tile::Crystal && !occupied.contains(&target) {
                        occupied.remove(&p);
                        occupied.insert(target);
                        positions[i] = target;
                    }
                }
            }

            positions.sort_unstable();
            assert_eq!(occupied.len(), positions.len(), "overlapping robots after step");
            for &p in &positions {
                assert_ne!(region.tiles[p], Tile::Crystal);
            }
        }

        positions
    }

    /// Independent unguided BFS for Part 2 directly over raw grid coordinates
    /// (zero automata compression, zero PDBs, zero A* heuristics).
    fn reference_broadcast_bfs(region: &Region) -> Result<u64, String> {
        let mut start = region.robots.clone();
        start.sort_unstable();

        if start.iter().all(|&p| region.tiles[p] == Tile::Shelter) {
            return Ok(0);
        }

        let mut seen = HashSet::new();
        let mut queue = VecDeque::new();
        seen.insert(start.clone());
        queue.push_back((start, 0u64));

        while let Some((state, dist)) = queue.pop_front() {
            if state.iter().all(|&p| region.tiles[p] == Tile::Shelter) {
                return Ok(dist);
            }

            for &dir in &Dir::ALL {
                let next = simulate_step_raw(region, &state, dir);
                if seen.insert(next.clone()) {
                    queue.push_back((next, dist + 1));
                }
            }
        }

        Err("Reference BFS found no valid broadcast sequence".to_string())
    }

    fn simulate_step_raw(region: &Region, state: &[usize], dir: Dir) -> Vec<usize> {
        simulate_broadcast_sequence_from(region, state, dir)
    }

    fn simulate_broadcast_sequence_from(region: &Region, state: &[usize], dir: Dir) -> Vec<usize> {
        let (dr, dc): (isize, isize) = match dir {
            Dir::Up => (-1, 0),
            Dir::Down => (1, 0),
            Dir::Left => (0, -1),
            Dir::Right => (0, 1),
        };
        let mut positions = state.to_vec();
        let mut order: Vec<usize> = (0..positions.len()).collect();
        order.sort_by_key(|&i| {
            let r = (positions[i] / region.cols) as isize;
            let c = (positions[i] % region.cols) as isize;
            -(r * dr + c * dc)
        });
        let mut occupied: HashSet<usize> = positions.iter().copied().collect();
        for i in order {
            let p = positions[i];
            let r = (p / region.cols) as isize + dr;
            let c = (p % region.cols) as isize + dc;
            if r >= 0 && r < region.rows as isize && c >= 0 && c < region.cols as isize {
                let target = (r as usize) * region.cols + (c as usize);
                if region.tiles[target] != Tile::Crystal && !occupied.contains(&target) {
                    occupied.remove(&p);
                    occupied.insert(target);
                    positions[i] = target;
                }
            }
        }
        positions.sort_unstable();
        positions
    }

    /// Independent flat unguided BFS over compressed single-robot automata
    /// (zero PDBs, zero CEGAR, zero heuristics) for cross-checking moderate-sized
    /// real puzzle regions like Region 1 and Region 5.
    fn reference_flat_automata_bfs(region: &Region) -> Result<u64, String> {
        let components = partition_components(region);
        let mut global_to_local = vec![usize::MAX; region.tiles.len()];
        let mut automata = Vec::new();
        for comp in &components {
            assert!(comp.robots.len() <= 1);
            if comp.robots.len() == 1 {
                automata.push(RobotAutomaton::from_component(
                    region,
                    comp,
                    &mut global_to_local,
                ));
            }
        }

        let k = automata.len();
        let mut strides = Vec::with_capacity(k);
        let mut total = 1usize;
        let mut start_idx = 0usize;
        for auto in &automata {
            strides.push(total);
            start_idx += auto.start * total;
            total *= auto.n;
        }

        let mut dist = vec![UNREACHABLE; total];
        let mut queue = VecDeque::new();
        dist[start_idx] = 0;
        queue.push_back(start_idx);

        let mut pos = vec![0usize; k];
        while let Some(idx) = queue.pop_front() {
            let d = dist[idx];
            let mut rem = idx;
            for r in 0..(k - 1) {
                let n = automata[r].n;
                pos[r] = rem % n;
                rem /= n;
            }
            pos[k - 1] = rem;

            if pos.iter().enumerate().all(|(r, &u)| automata[r].is_shelter[u]) {
                return Ok(u64::from(d));
            }

            for d_idx in 0..4 {
                let mut next_idx = 0usize;
                for r in 0..k {
                    next_idx += automata[r].next[pos[r]][d_idx] * strides[r];
                }
                if dist[next_idx] == UNREACHABLE {
                    dist[next_idx] = d + 1;
                    queue.push_back(next_idx);
                }
            }
        }

        Err("Flat automata BFS found no solution".to_string())
    }

    #[test]
    fn part1_statement_examples() {
        let regions = parse_input(STATEMENT_EXAMPLE).expect("valid statement example");
        assert_eq!(regions.len(), 3);

        let mins: Vec<u64> = regions
            .iter()
            .map(|r| min_instructions_region(r).expect("solvable example region"))
            .collect();
        assert_eq!(mins, vec![28, 36, 48]);
        assert_eq!(part1(STATEMENT_EXAMPLE), Ok(48_384));
    }

    #[test]
    fn part1_edge_cases_and_errors() {
        // Multi-robot congestion on a shared shelter corridor:
        // R1 at (1,1) -> S at (1,4) [dist 3], R2 at (1,3) -> S at (1,4) [dist 1].
        // Heuristic sum is 4, but R2 must step into (2,4) for R1 to occupy (1,4): 5 moves.
        let shared_corridor = "\
######
#@.@S#
####S#
######";
        assert_eq!(part1(shared_corridor), Ok(5));

        // Multi-robot non-greedy shelter selection:
        // (1,5) is closer to (3,4) [dist 3] than to (1,1) [dist 4],
        // while (4,4) only reaches (1,1) in 6 via (3,4). Optimal: 4 + 1 = 5.
        let shelter_choice = "\
#######
#S...@#
####.##
#...S.#
####@##
#######";
        assert_eq!(part1(shelter_choice), Ok(5));

        // T-junction where front robot vacates the junction into deeper shelter so rear passes.
        let t_junction = "\
#####
#@.@#
##.##
##S##
##S##
#####";
        assert_eq!(part1(t_junction), Ok(7));

        // CRLF line endings and extra leading/middle/trailing blank lines.
        let crlf_with_blanks = "\r\n\r\n#####\r\n#@.S#\r\n#####\r\n\r\n\r\n#####\r\n#S.@#\r\n#####\r\n\r\n";
        assert_eq!(part1(crlf_with_blanks), Ok(4));

        // Zero-robot region has minimum 0.
        let zero_robots = "\
#####
#..S#
#####";
        assert_eq!(part1(zero_robots), Ok(0));

        // Error cases.
        assert!(part1("").is_err());
        assert!(part1("\n  \n").is_err());
        assert!(part1("###\n#@S#\n###").is_err());
        assert!(part1("####\n#@X#\n####").is_err());
        assert!(part1("#####\n#@#S#\n#####").is_err());
        assert!(part1("######\n#@@.S#\n######").is_err());
    }

    #[test]
    fn part1_matches_independent_reference() {
        assert_eq!(
            part1(STATEMENT_EXAMPLE),
            reference_part1(STATEMENT_EXAMPLE)
        );

        let multi_robot_cases = [
            "######\n#@.@S#\n####S#\n######",
            "#######\n#S...@#\n####.##\n#...S.#\n####@##\n#######",
            "#####\n#@.@#\n##.##\n##S##\n##S##\n#####",
            "#######\n#S.@.@#\n##.####\n##S####\n#######",
        ];
        for case in multi_robot_cases {
            let regions = parse_input(case).unwrap();
            assert_eq!(
                min_instructions_region(&regions[0]),
                reference_min_instructions_region(&regions[0]),
                "Mismatch on:\n{case}"
            );
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let regions = parse_input(&real_input).expect("valid puzzle input");
            for (idx, region) in regions.iter().enumerate() {
                assert_eq!(
                    min_instructions_region(region),
                    reference_min_instructions_region(region),
                    "Mismatch on puzzle region {}",
                    idx + 1
                );
            }
            assert_eq!(part1(&real_input), reference_part1(&real_input));
        }
    }

    #[test]
    fn part2_statement_examples() {
        let regions = parse_input(STATEMENT_EXAMPLE).expect("valid statement example");
        let witnesses = [
            "RRRRDLLLLDDDDRRUURRDD",
            "DDRRRRDDLLDRDRRR",
            "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD",
        ];
        let expected_lens = [21u64, 16, 34];

        for ((region, &witness), &expected_len) in regions
            .iter()
            .zip(&witnesses)
            .zip(&expected_lens)
        {
            let seq = parse_dir_string(witness);
            assert_eq!(seq.len() as u64, expected_len);
            let final_pos = simulate_broadcast_sequence(region, &seq);
            assert_eq!(final_pos.len(), region.robots.len());
            assert!(final_pos.iter().all(|&p| region.tiles[p] == Tile::Shelter));
        }

        let mins: Vec<u64> = regions
            .iter()
            .map(|r| min_broadcast_instructions_region(r).expect("solvable broadcast region"))
            .collect();
        assert_eq!(mins, expected_lens);
        assert_eq!(part2(STATEMENT_EXAMPLE), Ok(11_424));
    }

    #[test]
    fn part2_edge_cases_and_errors() {
        // Shared-component broadcast collision / shelter chaining cases:
        let shared_spaced = "\
######
#@.@S#
####S#
######";
        // RRRR (or RRRDR):
        // R1: (1,1)->(1,2)->(1,3)->(1,4)->(2,4)=S; R2: (1,3)->(1,4)->(2,4)? No:
        // R (R1->1,2; R2->1,4=S), D (R1 blocked; R2->2,4=S), R (R1->1,3), R (R1->1,4=S) => 4!
        assert_eq!(part2(shared_spaced), Ok(4));

        let shared_adjacent = "\
######
#@@.S#
####S#
######";
        // R (both move right -> (1,2),(1,3)), R -> (1,3),(1,4=S), D -> (1,3),(2,4=S), R -> (1,4=S),(2,4=S) => 4!
        assert_eq!(part2(shared_adjacent), Ok(4));

        let tight_chain = "\
#####
#@@S#
###S#
#####";
        // R: (1,2)->(1,3)=S? Wait: R2 is at (1,2), R1 at (1,1).
        // R => (1,2),(1,3=S); D => (1,2),(2,3=S); R => (1,3=S),(2,3=S) => 3!
        assert_eq!(part2(tight_chain), Ok(3));

        // Individually reachable (Part 1 = 4) but broadcast-impossible (Part 2 = Err):
        // Moving Left/Right keeps opposite robots locked in symmetric dead ends.
        let broadcast_impossible = "\
#####
#@.S#
#####
#S.@#
#####";
        assert_eq!(part1(broadcast_impossible), Ok(4));
        assert!(part2(broadcast_impossible).is_err());

        // Zero-robot region has minimum 0.
        let zero_robots = "\
#####
#..S#
#####";
        assert_eq!(part2(zero_robots), Ok(0));

        // Extra shelters in a component (more shelters than robots).
        let extra_shelters = "\
######
#@.SS#
#..S.#
######";
        assert_eq!(part2(extra_shelters), Ok(2));

        // Error cases.
        assert!(part2("").is_err());
        assert!(part2("####\n#@X#\n####").is_err());
        assert!(part2("#####\n#@#S#\n#####").is_err());
        assert!(part2("######\n#@@.S#\n######").is_err());
    }

    #[test]
    fn part2_matches_independent_reference() {
        let statement_regions = parse_input(STATEMENT_EXAMPLE).unwrap();
        for (idx, region) in statement_regions.iter().enumerate() {
            let sol = solve_broadcast_region(region).unwrap();
            let final_pos = simulate_broadcast_sequence(region, &sol.sequence);
            assert_eq!(sol.sequence.len() as u64, sol.steps);
            assert!(final_pos.iter().all(|&p| region.tiles[p] == Tile::Shelter));
            assert_eq!(
                Ok(sol.steps),
                reference_broadcast_bfs(region),
                "Statement region {} mismatch",
                idx + 1
            );
        }

        let cases = [
            "######\n#@.@S#\n####S#\n######",
            "######\n#@@.S#\n####S#\n######",
            "#####\n#@@S#\n###S#\n#####",
            "######\n#@.SS#\n#..S.#\n######",
            "#####\n#@.S#\n#####\n#S.@#\n#####",
            "#######\n#S...@#\n####.##\n#...S.#\n####@##\n#######",
        ];
        for case in cases {
            let region = &parse_input(case).unwrap()[0];
            let actual = solve_broadcast_region(region);
            let expected = reference_broadcast_bfs(region);
            match (&actual, &expected) {
                (Ok(sol), Ok(exp)) => {
                    assert_eq!(sol.steps, *exp, "Mismatch on:\n{case}");
                    assert_eq!(sol.sequence.len() as u64, sol.steps);
                    let final_pos = simulate_broadcast_sequence(region, &sol.sequence);
                    assert!(final_pos.iter().all(|&p| region.tiles[p] == Tile::Shelter));
                }
                (Err(_), Err(_)) => {}
                _ => panic!("Result mismatch on:\n{case}\nactual={actual:?}, expected={expected:?}"),
            }
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let regions = parse_input(&real_input).expect("valid puzzle input");
            let mut expected_product = 1u128;

            for (idx, region) in regions.iter().enumerate() {
                let sol = solve_broadcast_region(region).expect("solvable puzzle region");
                assert_eq!(sol.sequence.len() as u64, sol.steps);
                let final_pos = simulate_broadcast_sequence(region, &sol.sequence);
                assert_eq!(final_pos.len(), region.robots.len());
                assert!(
                    final_pos.iter().all(|&p| region.tiles[p] == Tile::Shelter),
                    "Puzzle region {} simulated sequence did not end in shelters",
                    idx + 1
                );
                expected_product = expected_product
                    .checked_mul(u128::from(sol.steps))
                    .unwrap();
            }

            assert_eq!(part2(&real_input), Ok(expected_product));

            // Cross-check Region 1 (4 robots, 9x9) and Region 5 (2 robots, 49x49)
            // against an independent plain unguided BFS without PDBs or CEGAR.
            assert_eq!(
                min_broadcast_instructions_region(&regions[0]),
                reference_flat_automata_bfs(&regions[0])
            );
            assert_eq!(
                min_broadcast_instructions_region(&regions[4]),
                reference_flat_automata_bfs(&regions[4])
            );
        }
    }
}
