use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const UP: u8 = 1 << 0;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    const fn bit(self) -> u8 {
        1 << (self as u8)
    }

    const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

impl Tile {
    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b'#' => Some(Self::Obstruction),
            b'.' => Some(Self::Damaged),
            b'|' => Some(Self::Vertical),
            b'-' => Some(Self::Horizontal),
            b'F' => Some(Self::CornerF),
            b'7' => Some(Self::Corner7),
            b'L' => Some(Self::CornerL),
            b'J' => Some(Self::CornerJ),
            _ => None,
        }
    }

    #[cfg(test)]
    const fn to_char(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::CornerF => 'F',
            Self::Corner7 => '7',
            Self::CornerL => 'L',
            Self::CornerJ => 'J',
        }
    }

    const fn conn_mask(self) -> Option<u8> {
        match self {
            Self::Vertical => Some(UP | DOWN),
            Self::Horizontal => Some(LEFT | RIGHT),
            Self::CornerF => Some(DOWN | RIGHT),
            Self::Corner7 => Some(DOWN | LEFT),
            Self::CornerL => Some(UP | RIGHT),
            Self::CornerJ => Some(UP | LEFT),
            Self::Obstruction | Self::Damaged => None,
        }
    }

    const fn from_conn_mask(mask: u8) -> Option<Self> {
        match mask {
            m if m == (UP | DOWN) => Some(Self::Vertical),
            m if m == (LEFT | RIGHT) => Some(Self::Horizontal),
            m if m == (DOWN | RIGHT) => Some(Self::CornerF),
            m if m == (DOWN | LEFT) => Some(Self::Corner7),
            m if m == (UP | RIGHT) => Some(Self::CornerL),
            m if m == (UP | LEFT) => Some(Self::CornerJ),
            _ => None,
        }
    }

    const fn base_print_time(self) -> Option<u64> {
        match self {
            Self::Vertical => Some(2),
            Self::Horizontal => Some(3),
            Self::CornerF => Some(5),
            Self::Corner7 => Some(7),
            Self::CornerL => Some(11),
            Self::CornerJ => Some(13),
            Self::Obstruction | Self::Damaged => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    rows: usize,
    cols: usize,
    tiles: Vec<Tile>,
}

impl Board {
    fn index(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn neighbor(&self, row: usize, col: usize, dir: Dir) -> Option<(usize, usize)> {
        match dir {
            Dir::Up => row.checked_sub(1).map(|nr| (nr, col)),
            Dir::Right => (col + 1 < self.cols).then_some((row, col + 1)),
            Dir::Down => (row + 1 < self.rows).then_some((row + 1, col)),
            Dir::Left => col.checked_sub(1).map(|nc| (row, nc)),
        }
    }

    fn dir_between(&self, from: usize, to: usize) -> Option<Dir> {
        let fr = from / self.cols;
        let fc = from % self.cols;
        let tr = to / self.cols;
        let tc = to % self.cols;
        if fr == tr {
            if tc + 1 == fc {
                return Some(Dir::Left);
            }
            if fc + 1 == tc {
                return Some(Dir::Right);
            }
        } else if fc == tc {
            if tr + 1 == fr {
                return Some(Dir::Up);
            }
            if fr + 1 == tr {
                return Some(Dir::Down);
            }
        }
        None
    }

    #[cfg(test)]
    fn render(&self) -> String {
        let mut out = String::with_capacity(self.rows * (self.cols + 1));
        for row in 0..self.rows {
            if row > 0 {
                out.push('\n');
            }
            let start = row * self.cols;
            for &tile in &self.tiles[start..start + self.cols] {
                out.push(tile.to_char());
            }
        }
        out
    }
}

/// Parses the rectangular mainboard sketch from raw puzzle input.
fn parse_input(input: &str) -> Result<Board, String> {
    let raw_lines: Vec<&str> = input.lines().map(|line| line.trim_end_matches('\r')).collect();
    let first = raw_lines
        .iter()
        .position(|line| !line.is_empty())
        .ok_or_else(|| "Input is empty".to_string())?;
    let last = raw_lines
        .iter()
        .rposition(|line| !line.is_empty())
        .ok_or_else(|| "Input is empty".to_string())?;

    let lines = &raw_lines[first..=last];
    let rows = lines.len();
    let cols = lines[0].len();
    if cols == 0 {
        return Err("Grid width must be non-zero".to_string());
    }

    let mut tiles = Vec::with_capacity(rows * cols);
    for (row_idx, &line) in lines.iter().enumerate() {
        let line_no = first + row_idx + 1;
        if line.is_empty() {
            return Err(format!("Line {line_no}: unexpected blank line inside grid"));
        }
        if line.len() != cols {
            return Err(format!(
                "Line {line_no}: expected {cols} characters, found {}",
                line.len()
            ));
        }
        for (col_idx, byte) in line.bytes().enumerate() {
            let tile = Tile::from_byte(byte).ok_or_else(|| {
                format!(
                    "Line {line_no}, column {}: invalid tile '{}'",
                    col_idx + 1,
                    byte as char
                )
            })?;
            tiles.push(tile);
        }
    }

    Ok(Board { rows, cols, tiles })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Unknown,
    No,
    Yes,
}

/// Tracks connectivity along every vertical (horizontal neighbor) and horizontal
/// (vertical neighbor) grid boundary, including outer board borders.
#[derive(Clone)]
struct EdgeGrid {
    cols: usize,
    vert: Vec<Edge>,
    horiz: Vec<Edge>,
}

impl EdgeGrid {
    fn new(rows: usize, cols: usize) -> Self {
        let mut grid = Self {
            cols,
            vert: vec![Edge::Unknown; (rows + 1) * cols],
            horiz: vec![Edge::Unknown; rows * (cols + 1)],
        };
        for c in 0..cols {
            grid.vert[c] = Edge::No;
            grid.vert[rows * cols + c] = Edge::No;
        }
        for r in 0..rows {
            grid.horiz[r * (cols + 1)] = Edge::No;
            grid.horiz[r * (cols + 1) + cols] = Edge::No;
        }
        grid
    }

    fn slot_mut(&mut self, row: usize, col: usize, dir: Dir) -> &mut Edge {
        match dir {
            Dir::Up => &mut self.vert[row * self.cols + col],
            Dir::Down => &mut self.vert[(row + 1) * self.cols + col],
            Dir::Left => &mut self.horiz[row * (self.cols + 1) + col],
            Dir::Right => &mut self.horiz[row * (self.cols + 1) + col + 1],
        }
    }

    fn get(&self, row: usize, col: usize, dir: Dir) -> Edge {
        match dir {
            Dir::Up => self.vert[row * self.cols + col],
            Dir::Down => self.vert[(row + 1) * self.cols + col],
            Dir::Left => self.horiz[row * (self.cols + 1) + col],
            Dir::Right => self.horiz[row * (self.cols + 1) + col + 1],
        }
    }

    fn set(&mut self, row: usize, col: usize, dir: Dir, value: Edge) -> Result<bool, String> {
        let slot = self.slot_mut(row, col, dir);
        match *slot {
            Edge::Unknown => {
                *slot = value;
                Ok(true)
            }
            existing if existing == value => Ok(false),
            existing => Err(format!(
                "Edge conflict at row {}, col {} ({dir:?}): expected {value:?}, found {existing:?}",
                row + 1,
                col + 1
            )),
        }
    }
}

/// Deduces damaged traces iteratively using local degree-2 propagation.
fn deduce_traces(board: &Board) -> Result<Board, String> {
    let mut deduced = board.clone();
    let mut edges = EdgeGrid::new(board.rows, board.cols);
    let mut queue = VecDeque::new();
    let mut in_queue = vec![false; board.tiles.len()];

    for row in 0..board.rows {
        for col in 0..board.cols {
            let idx = board.index(row, col);
            let tile = board.tiles[idx];
            match tile {
                Tile::Damaged => {
                    in_queue[idx] = true;
                    queue.push_back((row, col));
                }
                Tile::Obstruction => {
                    for dir in Dir::ALL {
                        edges.set(row, col, dir, Edge::No)?;
                    }
                }
                _ => {
                    let mask = tile
                        .conn_mask()
                        .ok_or_else(|| "Trace tile missing connection mask".to_string())?;
                    for dir in Dir::ALL {
                        let edge_val = if mask & dir.bit() != 0 {
                            Edge::Yes
                        } else {
                            Edge::No
                        };
                        edges.set(row, col, dir, edge_val)?;
                    }
                }
            }
        }
    }

    while let Some((row, col)) = queue.pop_front() {
        let idx = deduced.index(row, col);
        in_queue[idx] = false;
        if deduced.tiles[idx] != Tile::Damaged {
            continue;
        }

        let mut yes_count = 0u8;
        let mut no_count = 0u8;
        for dir in Dir::ALL {
            match edges.get(row, col, dir) {
                Edge::Yes => yes_count += 1,
                Edge::No => no_count += 1,
                Edge::Unknown => {}
            }
        }

        if yes_count > 2 || no_count > 2 {
            return Err(format!(
                "Contradiction at row {}, col {}: {yes_count} forced connections, {no_count} blocked directions",
                row + 1,
                col + 1
            ));
        }

        if yes_count == 2 || no_count == 2 {
            let fill = if yes_count == 2 { Edge::No } else { Edge::Yes };
            let mut mask = 0u8;
            for dir in Dir::ALL {
                if edges.get(row, col, dir) == Edge::Unknown {
                    edges.set(row, col, dir, fill)?;
                    if let Some((nr, nc)) = deduced.neighbor(row, col, dir) {
                        let nidx = deduced.index(nr, nc);
                        if deduced.tiles[nidx] == Tile::Damaged && !in_queue[nidx] {
                            in_queue[nidx] = true;
                            queue.push_back((nr, nc));
                        }
                    }
                }
                if edges.get(row, col, dir) == Edge::Yes {
                    mask |= dir.bit();
                }
            }
            deduced.tiles[idx] = Tile::from_conn_mask(mask).ok_or_else(|| {
                format!(
                    "Invalid deduced connection mask {mask:#06b} at row {}, col {}",
                    row + 1,
                    col + 1
                )
            })?;
        }
    }

    Ok(deduced)
}

/// Computes the total print time in microseconds for all known and deduced traces.
fn print_time(board: &Board) -> Result<u64, String> {
    let mut total = 0u64;
    for row in 0..board.rows {
        for col in 0..board.cols {
            let tile = board.tiles[board.index(row, col)];
            if let Some(base) = tile.base_print_time() {
                let row_u64 = u64::try_from(row)
                    .map_err(|_| "Row index does not fit in u64".to_string())?;
                let col_u64 = u64::try_from(col)
                    .map_err(|_| "Column index does not fit in u64".to_string())?;
                let col_factor = col_u64
                    .checked_mul(1000)
                    .ok_or_else(|| "Column position factor overflows u64".to_string())?;
                let factor = 1u64
                    .checked_add(row_u64)
                    .and_then(|v| v.checked_add(col_factor))
                    .ok_or_else(|| "Position factor overflows u64".to_string())?;
                let tile_time = base
                    .checked_mul(factor)
                    .ok_or_else(|| "Tile print time overflows u64".to_string())?;
                total = total
                    .checked_add(tile_time)
                    .ok_or_else(|| "Total print time overflows u64".to_string())?;
            }
        }
    }
    Ok(total)
}

/// Solves Day 9 Part 1 from puzzle input text.
fn part1(input: &str) -> Result<u64, String> {
    let board = parse_input(input)?;
    let deduced = deduce_traces(&board)?;
    print_time(&deduced)
}

#[derive(Clone)]
struct LoopState {
    board: Board,
    edges: EdgeGrid,
    yes_deg: Vec<u8>,
    other_end: Vec<usize>,
    chain_len: Vec<usize>,
    total_traces: usize,
}

impl LoopState {
    fn enqueue_if_damaged(
        &self,
        row: usize,
        col: usize,
        queue: &mut VecDeque<(usize, usize)>,
        in_queue: &mut [bool],
    ) {
        let idx = self.board.index(row, col);
        if self.board.tiles[idx] == Tile::Damaged && !in_queue[idx] {
            in_queue[idx] = true;
            queue.push_back((row, col));
        }
    }

    fn set_edge_and_track(
        &mut self,
        row: usize,
        col: usize,
        dir: Dir,
        value: Edge,
        queue: &mut VecDeque<(usize, usize)>,
        in_queue: &mut [bool],
    ) -> Result<(), String> {
        if !self.edges.set(row, col, dir, value)? {
            return Ok(());
        }

        let u = self.board.index(row, col);
        self.enqueue_if_damaged(row, col, queue, in_queue);

        if let Some((nr, nc)) = self.board.neighbor(row, col, dir) {
            self.enqueue_if_damaged(nr, nc, queue, in_queue);
            if value == Edge::Yes {
                let v = self.board.index(nr, nc);
                self.yes_deg[u] += 1;
                self.yes_deg[v] += 1;
                if self.yes_deg[u] > 2 || self.yes_deg[v] > 2 {
                    return Err(format!(
                        "Degree overflow near row {}, col {}",
                        row + 1,
                        col + 1
                    ));
                }

                let eu = self.other_end[u];
                let ev = self.other_end[v];
                if eu == v {
                    let cycle_len = self.chain_len[u];
                    if cycle_len < self.total_traces {
                        return Err(format!(
                            "Premature closed loop of length {cycle_len} (expected {})",
                            self.total_traces
                        ));
                    }
                    return Ok(());
                }

                let new_len = self.chain_len[u] + self.chain_len[v];
                self.other_end[eu] = ev;
                self.other_end[ev] = eu;
                self.chain_len[eu] = new_len;
                self.chain_len[ev] = new_len;

                if new_len > 2
                    && new_len < self.total_traces
                    && let Some(adj_dir) = self.board.dir_between(eu, ev)
                {
                    let er = eu / self.board.cols;
                    let ec = eu % self.board.cols;
                    if self.edges.get(er, ec, adj_dir) == Edge::Unknown {
                        self.edges.set(er, ec, adj_dir, Edge::No)?;
                        self.enqueue_if_damaged(er, ec, queue, in_queue);
                        self.enqueue_if_damaged(
                            ev / self.board.cols,
                            ev % self.board.cols,
                            queue,
                            in_queue,
                        );
                    }
                }
            }
        }

        Ok(())
    }

    fn new(board: &Board) -> Result<(Self, VecDeque<(usize, usize)>, Vec<bool>), String> {
        let n = board.tiles.len();
        let total_traces = board
            .tiles
            .iter()
            .filter(|&&tile| tile != Tile::Obstruction)
            .count();
        let mut state = Self {
            board: board.clone(),
            edges: EdgeGrid::new(board.rows, board.cols),
            yes_deg: vec![0; n],
            other_end: (0..n).collect(),
            chain_len: vec![1; n],
            total_traces,
        };
        let mut queue = VecDeque::new();
        let mut in_queue = vec![false; n];

        for row in 0..board.rows {
            for col in 0..board.cols {
                let idx = board.index(row, col);
                match board.tiles[idx] {
                    Tile::Damaged => {
                        in_queue[idx] = true;
                        queue.push_back((row, col));
                    }
                    Tile::Obstruction => {
                        for dir in Dir::ALL {
                            state.set_edge_and_track(
                                row,
                                col,
                                dir,
                                Edge::No,
                                &mut queue,
                                &mut in_queue,
                            )?;
                        }
                    }
                    tile => {
                        let mask = tile
                            .conn_mask()
                            .ok_or_else(|| "Trace tile missing connection mask".to_string())?;
                        for dir in Dir::ALL {
                            let edge_val = if mask & dir.bit() != 0 {
                                Edge::Yes
                            } else {
                                Edge::No
                            };
                            state.set_edge_and_track(
                                row,
                                col,
                                dir,
                                edge_val,
                                &mut queue,
                                &mut in_queue,
                            )?;
                        }
                    }
                }
            }
        }

        Ok((state, queue, in_queue))
    }

    fn propagate(
        &mut self,
        queue: &mut VecDeque<(usize, usize)>,
        in_queue: &mut [bool],
    ) -> Result<(), String> {
        while let Some((row, col)) = queue.pop_front() {
            let idx = self.board.index(row, col);
            in_queue[idx] = false;
            if self.board.tiles[idx] != Tile::Damaged {
                continue;
            }

            let orig_edges = [
                self.edges.get(row, col, Dir::Up),
                self.edges.get(row, col, Dir::Right),
                self.edges.get(row, col, Dir::Down),
                self.edges.get(row, col, Dir::Left),
            ];
            let mut yes_count = 0u8;
            let mut no_count = 0u8;
            for edge in orig_edges {
                match edge {
                    Edge::Yes => yes_count += 1,
                    Edge::No => no_count += 1,
                    Edge::Unknown => {}
                }
            }

            if yes_count > 2 || no_count > 2 {
                return Err(format!(
                    "Contradiction at row {}, col {}: {yes_count} forced connections, {no_count} blocked directions",
                    row + 1,
                    col + 1
                ));
            }

            if yes_count == 2 || no_count == 2 {
                let fill = if yes_count == 2 { Edge::No } else { Edge::Yes };
                for dir in Dir::ALL {
                    if orig_edges[dir as usize] == Edge::Unknown {
                        self.set_edge_and_track(row, col, dir, fill, queue, in_queue)?;
                    }
                }
                let mut mask = 0u8;
                for dir in Dir::ALL {
                    if self.edges.get(row, col, dir) == Edge::Yes {
                        mask |= dir.bit();
                    }
                }
                self.board.tiles[idx] = Tile::from_conn_mask(mask).ok_or_else(|| {
                    format!(
                        "Invalid deduced connection mask {mask:#06b} at row {}, col {}",
                        row + 1,
                        col + 1
                    )
                })?;
            }
        }

        Ok(())
    }
}

/// Verifies that `solved` repairs all damaged tiles of `original` into a
/// single closed loop covering every non-obstruction tile.
fn verify_single_loop(original: &Board, solved: &Board) -> Result<(), String> {
    if original.rows != solved.rows || original.cols != solved.cols {
        return Err("Solved board dimensions do not match original board".to_string());
    }

    let mut total_traces = 0usize;
    let mut first_trace = None;

    for row in 0..solved.rows {
        for col in 0..solved.cols {
            let idx = solved.index(row, col);
            let orig_tile = original.tiles[idx];
            let solved_tile = solved.tiles[idx];

            match orig_tile {
                Tile::Obstruction => {
                    if solved_tile != Tile::Obstruction {
                        return Err(format!(
                            "Obstruction altered at row {}, col {}",
                            row + 1,
                            col + 1
                        ));
                    }
                    continue;
                }
                Tile::Damaged => {
                    if solved_tile == Tile::Damaged || solved_tile == Tile::Obstruction {
                        return Err(format!(
                            "Damaged tile not repaired at row {}, col {}",
                            row + 1,
                            col + 1
                        ));
                    }
                }
                known => {
                    if solved_tile != known {
                        return Err(format!(
                            "Original trace altered at row {}, col {}",
                            row + 1,
                            col + 1
                        ));
                    }
                }
            }

            total_traces += 1;
            if first_trace.is_none() {
                first_trace = Some(idx);
            }

            let mask = solved_tile
                .conn_mask()
                .ok_or_else(|| "Solved trace tile missing connection mask".to_string())?;
            for dir in Dir::ALL {
                let wants = mask & dir.bit() != 0;
                let neighbor_connects = match solved.neighbor(row, col, dir) {
                    None => false,
                    Some((nr, nc)) => solved.tiles[solved.index(nr, nc)]
                        .conn_mask()
                        .is_some_and(|nmask| nmask & dir.opposite().bit() != 0),
                };
                if wants != neighbor_connects {
                    return Err(format!(
                        "Broken connection at row {}, col {} ({dir:?})",
                        row + 1,
                        col + 1
                    ));
                }
            }
        }
    }

    let Some(start) = first_trace else {
        return Ok(());
    };

    let mut curr = start;
    let mut prev = usize::MAX;
    let mut visited = vec![false; solved.tiles.len()];
    let mut steps = 0usize;

    loop {
        if visited[curr] {
            if curr == start && steps == total_traces {
                return Ok(());
            }
            return Err(format!(
                "Traces do not form a single loop covering all {total_traces} tiles (visited {steps})"
            ));
        }

        visited[curr] = true;
        steps += 1;

        let row = curr / solved.cols;
        let col = curr % solved.cols;
        let mask = solved.tiles[curr]
            .conn_mask()
            .ok_or_else(|| "Encountered non-trace tile while walking loop".to_string())?;

        let mut next = None;
        for dir in Dir::ALL {
            if mask & dir.bit() != 0
                && let Some((nr, nc)) = solved.neighbor(row, col, dir)
            {
                let nidx = solved.index(nr, nc);
                if nidx != prev {
                    next = Some(nidx);
                    break;
                }
            }
        }

        prev = curr;
        curr = next.ok_or_else(|| "Loop terminated unexpectedly".to_string())?;
    }
}

fn search_single_loop(
    original: &Board,
    state: &LoopState,
    solutions: &mut Vec<Board>,
) -> Result<(), String> {
    if solutions.len() >= 2 {
        return Ok(());
    }

    let mut best: Option<(u8, usize, usize, Dir)> = None;
    for row in 0..state.board.rows {
        for col in 0..state.board.cols {
            let idx = state.board.index(row, col);
            if state.board.tiles[idx] != Tile::Damaged {
                continue;
            }
            let mut known = 0u8;
            let mut first_unknown = None;
            for dir in Dir::ALL {
                if state.edges.get(row, col, dir) == Edge::Unknown {
                    if first_unknown.is_none() {
                        first_unknown = Some(dir);
                    }
                } else {
                    known += 1;
                }
            }
            if let Some(dir) = first_unknown
                && best.is_none_or(|(best_known, ..)| known > best_known)
            {
                best = Some((known, row, col, dir));
                if known == 2 {
                    break;
                }
            }
        }
        if best.is_some_and(|(known, ..)| known == 2) {
            break;
        }
    }

    let Some((_, row, col, dir)) = best else {
        if verify_single_loop(original, &state.board).is_ok() {
            solutions.push(state.board.clone());
        }
        return Ok(());
    };

    for branch_val in [Edge::Yes, Edge::No] {
        let mut next_state = state.clone();
        let mut queue = VecDeque::new();
        let mut in_queue = vec![false; state.board.tiles.len()];
        if next_state
            .set_edge_and_track(row, col, dir, branch_val, &mut queue, &mut in_queue)
            .is_ok()
            && next_state.propagate(&mut queue, &mut in_queue).is_ok()
        {
            search_single_loop(original, &next_state, solutions)?;
            if solutions.len() >= 2 {
                return Ok(());
            }
        }
    }

    Ok(())
}

/// Solves Part 2 by completing all damaged traces into a single closed loop.
fn solve_single_loop(board: &Board) -> Result<Board, String> {
    let (mut state, mut queue, mut in_queue) = LoopState::new(board)?;
    state.propagate(&mut queue, &mut in_queue)?;

    if !state.board.tiles.contains(&Tile::Damaged) {
        verify_single_loop(board, &state.board)?;
        return Ok(state.board);
    }

    let mut solutions = Vec::new();
    search_single_loop(board, &state, &mut solutions)?;
    match solutions.len() {
        0 => Err("No single-loop solution exists".to_string()),
        1 => Ok(solutions.pop().expect("one solution")),
        _ => Err("Board has multiple valid single-loop solutions".to_string()),
    }
}

/// Solves Day 9 Part 2 from puzzle input text.
fn part2(input: &str) -> Result<u64, String> {
    let board = parse_input(input)?;
    let solved = solve_single_loop(&board)?;
    print_time(&solved)
}

/// Resolves `day09/input.txt` relative to the crate manifest directory so the
/// binary works whether run from the workspace root or inside `day09/`.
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

    const EXAMPLE_1: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE_1_EXPECTED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const TINY_EXAMPLE: &str = "\
F-7
|#|
L-J";

    const EXAMPLE_2: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const EXAMPLE_2_EXPECTED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    const EXAMPLE_1_PART2_EXPECTED: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const EXAMPLE_2_PART2_EXPECTED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    const ALL_TRACES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::CornerF,
        Tile::Corner7,
        Tile::CornerL,
        Tile::CornerJ,
    ];

    /// Runs AC-1 domain filtering on per-cell 6-bit trace domains until fixed point.
    fn propagate_ac1(board: &Board, domains: &mut [u8]) -> Result<(), String> {
        loop {
            let mut changed = false;
            for row in 0..board.rows {
                for col in 0..board.cols {
                    let idx = board.index(row, col);
                    if board.tiles[idx] == Tile::Obstruction {
                        continue;
                    }

                    let mut next_domain = domains[idx];
                    for dir in Dir::ALL {
                        let (can_connect, can_disconnect) = match board.neighbor(row, col, dir) {
                            None => (false, true),
                            Some((nr, nc)) => {
                                let nidx = board.index(nr, nc);
                                if board.tiles[nidx] == Tile::Obstruction {
                                    (false, true)
                                } else {
                                    let opp_bit = dir.opposite().bit();
                                    let mut conn = false;
                                    let mut disconn = false;
                                    let ndom = domains[nidx];
                                    for (bit_idx, &ntile) in ALL_TRACES.iter().enumerate() {
                                        if ndom & (1 << bit_idx) == 0 {
                                            continue;
                                        }
                                        let nmask = ntile.conn_mask().unwrap_or(0);
                                        if nmask & opp_bit != 0 {
                                            conn = true;
                                        } else {
                                            disconn = true;
                                        }
                                    }
                                    (conn, disconn)
                                }
                            }
                        };

                        let dir_bit = dir.bit();
                        for (bit_idx, &ctile) in ALL_TRACES.iter().enumerate() {
                            if next_domain & (1 << bit_idx) == 0 {
                                continue;
                            }
                            let wants_conn = ctile.conn_mask().unwrap_or(0) & dir_bit != 0;
                            let supported = if wants_conn {
                                can_connect
                            } else {
                                can_disconnect
                            };
                            if !supported {
                                next_domain &= !(1 << bit_idx);
                            }
                        }
                    }

                    if next_domain == 0 {
                        return Err(format!(
                            "Reference contradiction at row {}, col {}",
                            row + 1,
                            col + 1
                        ));
                    }
                    if next_domain != domains[idx] {
                        domains[idx] = next_domain;
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }
        Ok(())
    }

    fn init_domains(board: &Board) -> Result<Vec<u8>, String> {
        let mut domains = vec![0u8; board.tiles.len()];
        for (idx, &tile) in board.tiles.iter().enumerate() {
            domains[idx] = match tile {
                Tile::Obstruction => 0,
                Tile::Damaged => (1 << ALL_TRACES.len()) - 1,
                known => {
                    let pos = ALL_TRACES
                        .iter()
                        .position(|&candidate| candidate == known)
                        .ok_or_else(|| "Unknown trace tile".to_string())?;
                    1 << pos
                }
            };
        }
        Ok(domains)
    }

    /// Independent AC-1 fixed-point domain-filtering reference solver over the
    /// 6 valid trace shapes per cell (no shared edge arrays or worklist).
    fn deduce_domain_reference(board: &Board) -> Result<Board, String> {
        let mut domains = init_domains(board)?;
        propagate_ac1(board, &mut domains)?;

        let mut out_tiles = Vec::with_capacity(board.tiles.len());
        for (idx, &orig) in board.tiles.iter().enumerate() {
            if orig == Tile::Obstruction {
                out_tiles.push(Tile::Obstruction);
            } else {
                let dom = domains[idx];
                if dom.count_ones() == 1 {
                    out_tiles.push(ALL_TRACES[dom.trailing_zeros() as usize]);
                } else {
                    out_tiles.push(Tile::Damaged);
                }
            }
        }

        Ok(Board {
            rows: board.rows,
            cols: board.cols,
            tiles: out_tiles,
        })
    }

    fn part1_domain_reference(input: &str) -> Result<u64, String> {
        let board = parse_input(input)?;
        let deduced = deduce_domain_reference(&board)?;
        print_time(&deduced)
    }

    fn dsu_find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }

    fn edge_forced_yes(domain: u8, dir: Dir) -> bool {
        let bit = dir.bit();
        ALL_TRACES
            .iter()
            .enumerate()
            .all(|(i, tile)| (domain & (1 << i) == 0) || (tile.conn_mask().unwrap_or(0) & bit != 0))
    }

    fn strip_connecting(domain: &mut u8, dir: Dir) -> bool {
        let bit = dir.bit();
        let before = *domain;
        for (i, tile) in ALL_TRACES.iter().enumerate() {
            if (*domain & (1 << i) != 0) && (tile.conn_mask().unwrap_or(0) & bit != 0) {
                *domain &= !(1 << i);
            }
        }
        *domain != before
    }

    fn propagate_dsu_domains(
        board: &Board,
        domains: &mut [u8],
        total_traces: usize,
    ) -> Result<(), String> {
        let n = board.tiles.len();
        loop {
            propagate_ac1(board, domains)?;

            let mut parent: Vec<usize> = (0..n).collect();
            let mut size = vec![1usize; n];

            for row in 0..board.rows {
                for col in 0..board.cols {
                    let u = board.index(row, col);
                    if board.tiles[u] == Tile::Obstruction {
                        continue;
                    }
                    for dir in [Dir::Right, Dir::Down] {
                        if let Some((nr, nc)) = board.neighbor(row, col, dir) {
                            let v = board.index(nr, nc);
                            if board.tiles[v] != Tile::Obstruction && edge_forced_yes(domains[u], dir)
                            {
                                let ru = dsu_find(&mut parent, u);
                                let rv = dsu_find(&mut parent, v);
                                if ru == rv {
                                    if size[ru] < total_traces {
                                        return Err("Reference premature cycle".to_string());
                                    }
                                } else {
                                    parent[rv] = ru;
                                    size[ru] += size[rv];
                                }
                            }
                        }
                    }
                }
            }

            let mut changed = false;
            for row in 0..board.rows {
                for col in 0..board.cols {
                    let u = board.index(row, col);
                    if board.tiles[u] == Tile::Obstruction {
                        continue;
                    }
                    for dir in [Dir::Right, Dir::Down] {
                        if let Some((nr, nc)) = board.neighbor(row, col, dir) {
                            let v = board.index(nr, nc);
                            if board.tiles[v] == Tile::Obstruction || edge_forced_yes(domains[u], dir)
                            {
                                continue;
                            }
                            let ru = dsu_find(&mut parent, u);
                            let rv = dsu_find(&mut parent, v);
                            if ru == rv && size[ru] < total_traces {
                                if strip_connecting(&mut domains[u], dir) {
                                    changed = true;
                                }
                                if strip_connecting(&mut domains[v], dir.opposite()) {
                                    changed = true;
                                }
                                if domains[u] == 0 || domains[v] == 0 {
                                    return Err("Reference domain wiped out by subloop ban".to_string());
                                }
                            }
                        }
                    }
                }
            }

            if !changed {
                break;
            }
        }
        Ok(())
    }

    fn search_dsu_reference(
        board: &Board,
        domains: &[u8],
        total_traces: usize,
        solutions: &mut Vec<Board>,
    ) {
        if solutions.len() >= 2 {
            return;
        }
        let mut best_cell = None;
        for (idx, &dom) in domains.iter().enumerate() {
            if board.tiles[idx] == Tile::Obstruction {
                continue;
            }
            let ones = dom.count_ones();
            if ones > 1 && best_cell.is_none_or(|(_, best_ones)| ones < best_ones) {
                best_cell = Some((idx, ones));
            }
        }

        let Some((idx, _)) = best_cell else {
            let mut out_tiles = Vec::with_capacity(board.tiles.len());
            for (i, &orig) in board.tiles.iter().enumerate() {
                if orig == Tile::Obstruction {
                    out_tiles.push(Tile::Obstruction);
                } else {
                    out_tiles.push(ALL_TRACES[domains[i].trailing_zeros() as usize]);
                }
            }
            let candidate = Board {
                rows: board.rows,
                cols: board.cols,
                tiles: out_tiles,
            };
            if verify_single_loop(board, &candidate).is_ok() {
                solutions.push(candidate);
            }
            return;
        };

        let dom = domains[idx];
        for bit_idx in 0..ALL_TRACES.len() {
            if dom & (1 << bit_idx) == 0 {
                continue;
            }
            let mut next_domains = domains.to_vec();
            next_domains[idx] = 1 << bit_idx;
            if propagate_dsu_domains(board, &mut next_domains, total_traces).is_ok() {
                search_dsu_reference(board, &next_domains, total_traces, solutions);
                if solutions.len() >= 2 {
                    return;
                }
            }
        }
    }

    /// Independent Part 2 reference solver combining AC-1 domain filtering,
    /// Disjoint Set Union subloop pruning, and candidate-tile branching.
    fn solve_dsu_domain_reference(board: &Board) -> Result<Board, String> {
        let total_traces = board
            .tiles
            .iter()
            .filter(|&&tile| tile != Tile::Obstruction)
            .count();
        let mut domains = init_domains(board)?;
        propagate_dsu_domains(board, &mut domains, total_traces)?;
        let mut solutions = Vec::new();
        search_dsu_reference(board, &domains, total_traces, &mut solutions);
        match solutions.len() {
            0 => Err("Reference: no single-loop solution exists".to_string()),
            1 => Ok(solutions.pop().expect("one solution")),
            _ => Err("Reference: multiple single-loop solutions exist".to_string()),
        }
    }

    fn part2_dsu_reference(input: &str) -> Result<u64, String> {
        let board = parse_input(input)?;
        let solved = solve_dsu_domain_reference(&board)?;
        print_time(&solved)
    }

    #[test]
    fn statement_examples_match_grid_and_print_time() {
        let deduced1 = deduce_traces(&parse_input(EXAMPLE_1).unwrap()).unwrap();
        assert_eq!(deduced1.render(), EXAMPLE_1_EXPECTED);
        assert_eq!(part1(EXAMPLE_1), Ok(290_521));

        let deduced_tiny = deduce_traces(&parse_input(TINY_EXAMPLE).unwrap()).unwrap();
        assert_eq!(deduced_tiny.render(), TINY_EXAMPLE);
        assert_eq!(part1(TINY_EXAMPLE), Ok(50_104));

        let deduced2 = deduce_traces(&parse_input(EXAMPLE_2).unwrap()).unwrap();
        assert_eq!(deduced2.render(), EXAMPLE_2_EXPECTED);
        assert_eq!(part1(EXAMPLE_2), Ok(1_853_455));

        // Verify the 26x3 bottom-right 'J' position-factor illustration from the statement.
        let mut rows_26x3 = vec!["###"; 26];
        rows_26x3[24] = "##.";
        rows_26x3[25] = "#.J";
        let board_26x3 = parse_input(&rows_26x3.join("\n")).unwrap();
        // Bottom-right tile alone: 13 * (1 + 25 + 2000) = 26338.
        assert_eq!(print_time(&board_26x3), Ok(26_338));
    }

    #[test]
    fn handles_edge_cases() {
        assert_eq!(part1("#"), Ok(0));

        let two_by_two = "..\n..";
        let deduced_2x2 = deduce_traces(&parse_input(two_by_two).unwrap()).unwrap();
        assert_eq!(deduced_2x2.render(), "F7\nLJ");
        // (0,0) F: 5*1 = 5; (0,1) 7: 7*1001 = 7007; (1,0) L: 11*2 = 22; (1,1) J: 13*1002 = 13026.
        assert_eq!(part1(two_by_two), Ok(5 + 7_007 + 22 + 13_026));

        let crlf_with_blanks = "\r\n\r\nF-7\r\n|#|\r\nL-J\r\n\r\n";
        assert_eq!(part1(crlf_with_blanks), Ok(50_104));

        // Isolated 2x2 damaged interior inside a closed outer loop deduces to an inner 2x2 loop.
        let closed_interior = "\
F--7
|..|
|..|
L--J";
        let deduced_closed = deduce_traces(&parse_input(closed_interior).unwrap()).unwrap();
        assert_eq!(deduced_closed.render(), "F--7\n|F7|\n|LJ|\nL--J");
        assert_eq!(
            part1(closed_interior),
            part1_domain_reference(closed_interior)
        );

        // Blank 4x4 grid deduces only its four corners, leaving all 12 other cells damaged.
        let blank_4x4 = "\
....
....
....
....";
        let deduced_4x4 = deduce_traces(&parse_input(blank_4x4).unwrap()).unwrap();
        assert_eq!(deduced_4x4.render(), "F..7\n....\n....\nL..J");
        assert_eq!(part1(blank_4x4), part1_domain_reference(blank_4x4));

        // Idempotence: running deduce_traces on already-deduced Example 1 leaves it unchanged.
        let rededuced_1 = deduce_traces(&parse_input(EXAMPLE_1_EXPECTED).unwrap()).unwrap();
        assert_eq!(rededuced_1.render(), EXAMPLE_1_EXPECTED);
    }

    #[test]
    fn rejects_invalid_and_contradictory_inputs() {
        assert!(part1("").is_err());
        assert!(part1("   \r\n\t \n").is_err());
        assert!(part1("F-7\n\nL-J").is_err());
        assert!(part1("F-7\nL-").is_err());
        assert!(part1("F-7\n|X|\nL-J").is_err());

        // Border violation: vertical trace on top edge.
        assert!(part1("|").is_err());
        // Adjacent mismatch: F points right, | does not point left.
        assert!(part1("F|\nLJ").is_err());
        // Trace pointing into obstruction.
        assert!(part1("F#\nLJ").is_err());
        // Single damaged cell has no neighbors to connect to.
        assert!(part1(".").is_err());
        // Corner with 3 adjacent incoming traces forces contradiction.
        assert!(part1("F.\n|F").is_err());
        // Forced dead-end in 1x2.
        assert!(part1("..").is_err());
    }

    #[test]
    fn matches_independent_domain_reference() {
        let synthetic_boards = [
            EXAMPLE_1,
            TINY_EXAMPLE,
            EXAMPLE_2,
            "..\n..",
            "....\n.##.\n.##.\n....",
            "F..7\n....\n....\nL..J",
            "......\n.#..#.\n......\n......",
        ];

        for &board_str in &synthetic_boards {
            let board = parse_input(board_str).unwrap();
            let fast = deduce_traces(&board).unwrap();
            let reference = deduce_domain_reference(&board).unwrap();
            assert_eq!(fast, reference, "deduction mismatch on:\n{board_str}");
            assert_eq!(part1(board_str), part1_domain_reference(board_str));
        }

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let board = parse_input(&real_input).expect("valid puzzle input");
            let fast = deduce_traces(&board).expect("valid deduction on puzzle input");
            let reference =
                deduce_domain_reference(&board).expect("valid reference deduction on puzzle input");
            assert_eq!(fast, reference);
            assert_eq!(part1(&real_input), part1_domain_reference(&real_input));
        }
    }

    #[test]
    fn part2_statement_examples_match_grid_and_print_time() {
        let solved1 = solve_single_loop(&parse_input(EXAMPLE_1).unwrap()).unwrap();
        assert_eq!(solved1.render(), EXAMPLE_1_PART2_EXPECTED);
        assert_eq!(part2(EXAMPLE_1), Ok(662_985));

        let solved_tiny = solve_single_loop(&parse_input(TINY_EXAMPLE).unwrap()).unwrap();
        assert_eq!(solved_tiny.render(), TINY_EXAMPLE);
        assert_eq!(part2(TINY_EXAMPLE), Ok(50_104));

        let solved2 = solve_single_loop(&parse_input(EXAMPLE_2).unwrap()).unwrap();
        assert_eq!(solved2.render(), EXAMPLE_2_PART2_EXPECTED);
        assert_eq!(part2(EXAMPLE_2), Ok(2_663_193));
    }

    #[test]
    fn part2_handles_edge_cases_and_rejects_unsolvable_or_ambiguous() {
        assert_eq!(part2("#"), Ok(0));
        assert_eq!(part2("..\n.."), Ok(20_060));

        // Disjoint inner/outer loops pass Part 1 but fail Part 2 single-loop requirement.
        let disjoint_nested = "\
F--7
|..|
|..|
L--J";
        assert!(part1(disjoint_nested).is_ok());
        assert!(part2(disjoint_nested).is_err());

        // Two disconnected loops separated by obstructions.
        let two_loops = "\
F7#F7
LJ#LJ";
        assert!(part2(two_loops).is_err());

        // Blank 4x4 grid has multiple valid Hamiltonian cycles (ambiguous).
        let ambiguous_4x4 = "\
....
....
....
....";
        assert!(part2(ambiguous_4x4).is_err());

        // Input forcing a premature 2x2 subloop inside a 4x4 board.
        let premature_subloop = "\
....
.J..
....
....";
        assert!(part2(premature_subloop).is_err());

        // Odd number of non-obstruction cells (15) cannot form a closed loop on a grid.
        let odd_traces = "\
....
.#..
....
....";
        assert!(part2(odd_traces).is_err());
        assert!(part2_dsu_reference(odd_traces).is_err());
    }

    #[test]
    fn part2_matches_independent_dsu_reference() {
        let valid_boards = [
            EXAMPLE_1,
            TINY_EXAMPLE,
            EXAMPLE_2,
            "..\n..",
            "....\n.##.\n.##.\n....",
            "....\n.##.\n....\n....",
        ];

        for &board_str in &valid_boards {
            let board = parse_input(board_str).unwrap();
            let solved = solve_single_loop(&board).unwrap();
            let reference = solve_dsu_domain_reference(&board).unwrap();
            assert_eq!(solved, reference, "Part 2 mismatch on:\n{board_str}");
            assert_eq!(part2(board_str), part2_dsu_reference(board_str));
            verify_single_loop(&board, &solved).expect("valid single loop");
        }

        // Also cross-check an ambiguous board where both solvers reject multiplicity.
        let ambiguous_4x4 = "....\n....\n....\n....";
        assert!(part2(ambiguous_4x4).is_err());
        assert!(part2_dsu_reference(ambiguous_4x4).is_err());

        if let Ok(real_input) = fs::read_to_string(default_input_path()) {
            let board = parse_input(&real_input).expect("valid puzzle input");
            let solved = solve_single_loop(&board).expect("valid Part 2 solution on puzzle input");
            let reference = solve_dsu_domain_reference(&board)
                .expect("valid Part 2 DSU reference on puzzle input");
            assert_eq!(solved, reference);
            verify_single_loop(&board, &solved).expect("real puzzle output forms one single loop");
            assert_eq!(part2(&real_input), part2_dsu_reference(&real_input));
        }
    }
}
