//! Pure match-3 board logic. No rendering or engine dependencies live here so the
//! rules can be unit tested quickly and trusted by the presentation layer.

use std::collections::{BTreeSet, VecDeque};

pub const N: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum GemColor {
    Ruby,
    Topaz,
    Citrine,
    Emerald,
    Sapphire,
    Amethyst,
    Diamond,
}

impl GemColor {
    pub const ALL: [GemColor; 7] = [
        GemColor::Ruby,
        GemColor::Topaz,
        GemColor::Citrine,
        GemColor::Emerald,
        GemColor::Sapphire,
        GemColor::Amethyst,
        GemColor::Diamond,
    ];

    pub fn index(self) -> usize {
        match self {
            GemColor::Ruby => 0,
            GemColor::Topaz => 1,
            GemColor::Citrine => 2,
            GemColor::Emerald => 3,
            GemColor::Sapphire => 4,
            GemColor::Amethyst => 5,
            GemColor::Diamond => 6,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Special {
    None,
    /// Match four in a row. Detonates a 3x3 area.
    Flame,
    /// Match five in an L or T shape. Clears its row and column.
    Star,
    /// Match five in a straight line. Swapped to clear every gem of one color.
    Hyper,
    /// Lightning-mode bonus gem. Clears normally and adds time.
    Clock,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gem {
    pub color: GemColor,
    pub special: Special,
}

impl Gem {
    pub const fn new(color: GemColor) -> Self {
        Self {
            color,
            special: Special::None,
        }
    }

    pub const fn special(color: GemColor, special: Special) -> Self {
        Self { color, special }
    }

    pub fn matches_color(self, other: Gem) -> bool {
        self.special != Special::Hyper
            && other.special != Special::Hyper
            && self.color == other.color
    }
}

/// Board coordinates. row 0 is the top of the board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Pos {
    pub row: usize,
    pub col: usize,
}

impl Pos {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    pub fn is_adjacent(self, other: Pos) -> bool {
        let dr = self.row.abs_diff(other.row);
        let dc = self.col.abs_diff(other.col);
        dr + dc == 1
    }

    pub fn index(self) -> usize {
        self.row * N + self.col
    }
}

/// Small deterministic RNG so demo seeds and tests are reproducible.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }

    pub fn from_entropy() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678);
        Self::new(t ^ (std::process::id() as u64).rotate_left(17))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    pub fn f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.below(i + 1);
            slice.swap(i, j);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Board {
    pub grid: [[Option<Gem>; N]; N],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub cells: [Pos; N],
    pub len: usize,
    pub horizontal: bool,
}

impl Run {
    pub fn as_slice(&self) -> &[Pos] {
        &self.cells[..self.len]
    }
}

#[derive(Clone, Debug)]
pub struct MatchGroup {
    pub color: GemColor,
    pub cells: Vec<Pos>,
    pub special: Special,
    pub origin: Pos,
    pub longest_run: usize,
    pub horizontal: bool,
    pub vertical: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FallMove {
    /// Logical source row. New gems use a negative row above the board.
    pub from_row: i32,
    pub to: Pos,
    pub gem: Gem,
    pub is_new: bool,
}

#[derive(Clone, Debug)]
pub struct Resolution {
    /// Every cell whose gem was destroyed, excluding cells where a new special spawns.
    pub cleared: Vec<Pos>,
    /// The gems that occupied the cleared cells, captured for colored effects.
    pub cleared_gems: Vec<(Pos, Gem)>,
    pub groups: Vec<MatchGroup>,
    pub created: Vec<(Pos, Gem)>,
    pub fired: Vec<(Pos, Special)>,
    pub clocks_cleared: u32,
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub const fn new() -> Self {
        Self {
            grid: [[None; N]; N],
        }
    }

    pub fn new_random(rng: &mut Rng) -> Self {
        for _ in 0..500 {
            let mut board = Self::new();
            for r in 0..N {
                for c in 0..N {
                    let mut choices = GemColor::ALL;
                    rng.shuffle(&mut choices);
                    let mut picked = choices[0];
                    for color in choices {
                        if !board.would_make_immediate_run(r, c, color) {
                            picked = color;
                            break;
                        }
                    }
                    board.grid[r][c] = Some(Gem::new(picked));
                }
            }
            if board.find_matches(None).is_empty() && board.find_hint().is_some() {
                return board;
            }
        }
        // Practically unreachable, but always return a playable board.
        let mut board = Self::new();
        for r in 0..N {
            for c in 0..N {
                board.grid[r][c] = Some(Gem::new(GemColor::from_index((r * 2 + c) % 7)));
            }
        }
        board
    }

    fn would_make_immediate_run(&self, r: usize, c: usize, color: GemColor) -> bool {
        if c >= 2
            && self.grid[r][c - 1].map(|g| g.color) == Some(color)
            && self.grid[r][c - 2].map(|g| g.color) == Some(color)
        {
            return true;
        }
        if r >= 2
            && self.grid[r - 1][c].map(|g| g.color) == Some(color)
            && self.grid[r - 2][c].map(|g| g.color) == Some(color)
        {
            return true;
        }
        false
    }

    pub fn gem(&self, p: Pos) -> Option<Gem> {
        self.grid[p.row][p.col]
    }

    pub fn set(&mut self, p: Pos, gem: Option<Gem>) {
        self.grid[p.row][p.col] = gem;
    }

    pub fn swap(&mut self, a: Pos, b: Pos) {
        let ga = self.grid[a.row][a.col];
        let gb = self.grid[b.row][b.col];
        self.grid[a.row][a.col] = gb;
        self.grid[b.row][b.col] = ga;
    }

    pub fn all_positions() -> impl Iterator<Item = Pos> {
        (0..N).flat_map(|row| (0..N).map(move |col| Pos::new(row, col)))
    }

    pub fn is_full(&self) -> bool {
        Self::all_positions().all(|p| self.gem(p).is_some())
    }

    pub fn count_gems(&self) -> usize {
        Self::all_positions()
            .filter(|&p| self.gem(p).is_some())
            .count()
    }

    pub fn find_matches(&self, focus: Option<Pos>) -> Vec<MatchGroup> {
        let mut runs: Vec<Run> = Vec::new();

        // Horizontal runs.
        for row in 0..N {
            let mut col = 0;
            while col < N {
                let Some(start_gem) = self.grid[row][col] else {
                    col += 1;
                    continue;
                };
                if start_gem.special == Special::Hyper {
                    col += 1;
                    continue;
                }
                let color = start_gem.color;
                let start = col;
                col += 1;
                while col < N
                    && self.grid[row][col].map(|g| g.special != Special::Hyper && g.color == color)
                        == Some(true)
                {
                    col += 1;
                }
                let len = col - start;
                if len >= 3 {
                    let mut run = Run {
                        cells: [Pos::new(0, 0); N],
                        len,
                        horizontal: true,
                    };
                    for (i, c) in (start..col).enumerate() {
                        run.cells[i] = Pos::new(row, c);
                    }
                    runs.push(run);
                }
            }
        }

        // Vertical runs.
        for col in 0..N {
            let mut row = 0;
            while row < N {
                let Some(start_gem) = self.grid[row][col] else {
                    row += 1;
                    continue;
                };
                if start_gem.special == Special::Hyper {
                    row += 1;
                    continue;
                }
                let color = start_gem.color;
                let start = row;
                row += 1;
                while row < N
                    && self.grid[row][col].map(|g| g.special != Special::Hyper && g.color == color)
                        == Some(true)
                {
                    row += 1;
                }
                let len = row - start;
                if len >= 3 {
                    let mut run = Run {
                        cells: [Pos::new(0, 0); N],
                        len,
                        horizontal: false,
                    };
                    for (i, r) in (start..row).enumerate() {
                        run.cells[i] = Pos::new(r, col);
                    }
                    runs.push(run);
                }
            }
        }

        if runs.is_empty() {
            return Vec::new();
        }

        // Runs that share a cell belong to the same simultaneous match group (L/T shapes).
        let mut cell_runs: Vec<Vec<usize>> = vec![Vec::new(); N * N];
        for (i, run) in runs.iter().enumerate() {
            for p in run.as_slice() {
                cell_runs[p.index()].push(i);
            }
        }

        let mut visited = vec![false; runs.len()];
        let mut groups = Vec::new();
        for seed in 0..runs.len() {
            if visited[seed] {
                continue;
            }
            let mut queue = VecDeque::from([seed]);
            visited[seed] = true;
            let mut component = Vec::new();
            while let Some(ri) = queue.pop_front() {
                component.push(ri);
                for p in runs[ri].as_slice() {
                    for &rj in &cell_runs[p.index()] {
                        if !visited[rj] {
                            visited[rj] = true;
                            queue.push_back(rj);
                        }
                    }
                }
            }

            let mut cells = BTreeSet::new();
            let mut color = None;
            let mut longest_run = 0;
            let mut horizontal = false;
            let mut vertical = false;
            for &ri in &component {
                let run = &runs[ri];
                longest_run = longest_run.max(run.len);
                horizontal |= run.horizontal;
                vertical |= !run.horizontal;
                if color.is_none() {
                    color = self.grid[run.cells[0].row][run.cells[0].col].map(|g| g.color);
                }
                for p in run.as_slice() {
                    cells.insert(*p);
                }
            }
            let Some(color) = color else { continue };

            let special = if longest_run >= 5 {
                Special::Hyper
            } else if horizontal && vertical {
                Special::Star
            } else if longest_run == 4 {
                Special::Flame
            } else {
                Special::None
            };

            // Prefer the gem the player just moved, but never overwrite a power gem.
            let focus_cell = focus.filter(|p| cells.contains(p) && self.is_plain(*p));
            let origin = if let Some(p) = focus_cell {
                p
            } else {
                self.choose_origin(&component, &runs, &cells, horizontal, vertical)
            };

            groups.push(MatchGroup {
                color,
                cells: cells.into_iter().collect(),
                special,
                origin,
                longest_run,
                horizontal,
                vertical,
            });
        }

        groups
    }

    fn is_plain(&self, p: Pos) -> bool {
        self.grid[p.row][p.col]
            .map(|g| g.special == Special::None)
            .unwrap_or(false)
    }

    fn choose_origin(
        &self,
        component: &[usize],
        runs: &[Run],
        cells: &BTreeSet<Pos>,
        horizontal: bool,
        vertical: bool,
    ) -> Pos {
        // The intersection of an L/T match is the most satisfying place for a Star.
        if horizontal && vertical {
            for &hi in component {
                if !runs[hi].horizontal {
                    continue;
                }
                for &vi in component {
                    if runs[vi].horizontal {
                        continue;
                    }
                    for h in runs[hi].as_slice() {
                        if runs[vi].as_slice().contains(h) && self.is_plain(*h) {
                            return *h;
                        }
                    }
                }
            }
        }

        // Otherwise the middle of the longest run.
        let mut best = &runs[component[0]];
        for &ri in component {
            if runs[ri].len > best.len {
                best = &runs[ri];
            }
        }
        if let Some(p) = best
            .as_slice()
            .get(best.len / 2)
            .filter(|p| self.is_plain(**p))
        {
            return *p;
        }
        // Fall back to any plain gem, then any gem at all.
        cells
            .iter()
            .copied()
            .find(|p| self.is_plain(*p))
            .unwrap_or_else(|| *cells.iter().next().unwrap())
    }

    /// Resolve one wave of matches, including chained power-gem detonations.
    /// Board data is updated: matched gems are removed and new power gems are placed.
    pub fn resolve_matches(&mut self, focus: Option<Pos>) -> Option<Resolution> {
        let groups = self.find_matches(focus);
        if groups.is_empty() {
            return None;
        }

        let mut clear: BTreeSet<Pos> = groups
            .iter()
            .flat_map(|g| g.cells.iter().copied())
            .collect();
        let mut created = Vec::new();
        for group in &groups {
            if group.special != Special::None && self.is_plain(group.origin) {
                created.push((group.origin, Gem::special(group.color, group.special)));
            }
        }
        let protected: BTreeSet<Pos> = created.iter().map(|(p, _)| *p).collect();

        let (mut final_clear, fired) = self.expand_specials(clear.clone(), &protected);
        // Created gems survive even if another explosion covered their cell.
        for p in &protected {
            final_clear.remove(p);
        }
        clear = final_clear;

        let mut clocks_cleared = 0;
        let mut cleared_gems = Vec::new();
        for &p in &clear {
            if let Some(gem) = self.grid[p.row][p.col] {
                cleared_gems.push((p, gem));
                if gem.special == Special::Clock {
                    clocks_cleared += 1;
                }
            }
            self.grid[p.row][p.col] = None;
        }
        for (p, gem) in &created {
            self.grid[p.row][p.col] = Some(*gem);
        }

        Some(Resolution {
            cleared: clear.into_iter().collect(),
            cleared_gems,
            groups,
            created,
            fired,
            clocks_cleared,
        })
    }

    /// Expand a set of cleared cells through every power gem caught in the blast.
    fn expand_specials(
        &self,
        initial: BTreeSet<Pos>,
        protected: &BTreeSet<Pos>,
    ) -> (BTreeSet<Pos>, Vec<(Pos, Special)>) {
        let mut clear = initial;
        let mut fired = Vec::new();
        let mut processed: BTreeSet<Pos> = BTreeSet::new();
        let mut queue: VecDeque<Pos> = clear.iter().copied().collect();

        while let Some(p) = queue.pop_front() {
            if protected.contains(&p) || !processed.insert(p) {
                continue;
            }
            let Some(gem) = self.grid[p.row][p.col] else {
                continue;
            };
            match gem.special {
                Special::None | Special::Clock => {}
                Special::Flame => {
                    fired.push((p, Special::Flame));
                    for dr in -1i32..=1 {
                        for dc in -1i32..=1 {
                            if let Some(n) = offset_pos(p, dr, dc) {
                                if !protected.contains(&n) && self.gem(n).is_some() {
                                    if clear.insert(n) {
                                        queue.push_back(n);
                                    }
                                }
                            }
                        }
                    }
                }
                Special::Star => {
                    fired.push((p, Special::Star));
                    for c in 0..N {
                        let n = Pos::new(p.row, c);
                        if !protected.contains(&n) && self.gem(n).is_some() && clear.insert(n) {
                            queue.push_back(n);
                        }
                    }
                    for r in 0..N {
                        let n = Pos::new(r, p.col);
                        if !protected.contains(&n) && self.gem(n).is_some() && clear.insert(n) {
                            queue.push_back(n);
                        }
                    }
                }
                Special::Hyper => {
                    fired.push((p, Special::Hyper));
                    for n in Self::all_positions() {
                        if !protected.contains(&n)
                            && self.gem(n).map(|g| g.color) == Some(gem.color)
                            && clear.insert(n)
                        {
                            queue.push_back(n);
                        }
                    }
                }
            }
        }

        (clear, fired)
    }

    /// Triggered by swapping a Hyper gem. Returns a resolution with no match groups.
    pub fn hyper_swap(&mut self, a: Pos, b: Pos) -> Option<Resolution> {
        let ga = self.gem(a)?;
        let gb = self.gem(b)?;
        if ga.special != Special::Hyper && gb.special != Special::Hyper {
            return None;
        }

        let both_hyper = ga.special == Special::Hyper && gb.special == Special::Hyper;
        let target_color = if ga.special == Special::Hyper {
            gb.color
        } else {
            ga.color
        };

        let mut initial = BTreeSet::new();
        initial.insert(a);
        initial.insert(b);
        for p in Self::all_positions() {
            if let Some(g) = self.gem(p) {
                if g.special != Special::Hyper && (both_hyper || g.color == target_color) {
                    initial.insert(p);
                }
            }
        }
        let protected = BTreeSet::new();
        let (clear, fired) = self.expand_specials(initial, &protected);
        let mut clocks_cleared = 0;
        let mut cleared_gems = Vec::new();
        for &p in &clear {
            if let Some(gem) = self.grid[p.row][p.col] {
                cleared_gems.push((p, gem));
                if gem.special == Special::Clock {
                    clocks_cleared += 1;
                }
            }
            self.grid[p.row][p.col] = None;
        }

        Some(Resolution {
            cleared: clear.into_iter().collect(),
            cleared_gems,
            groups: Vec::new(),
            created: Vec::new(),
            fired,
            clocks_cleared,
        })
    }

    /// Move gems down into holes and materialize new gems above the board.
    /// The board is mutated to the settled state. Renderers can consume the moves
    /// as animations; all existing moves are returned bottom-first per column.
    pub fn collapse(&mut self, rng: &mut Rng) -> Vec<FallMove> {
        let mut moves = Vec::new();
        for col in 0..N {
            let mut write = N as i32 - 1;
            for row in (0..N).rev() {
                if let Some(gem) = self.grid[row][col].take() {
                    self.grid[write as usize][col] = Some(gem);
                    if write != row as i32 {
                        moves.push(FallMove {
                            from_row: row as i32,
                            to: Pos::new(write as usize, col),
                            gem,
                            is_new: false,
                        });
                    }
                    write -= 1;
                }
            }

            let missing = write + 1;
            for k in 0..missing {
                let target_row = write - k;
                let color = GemColor::from_index(rng.below(7));
                let gem = Gem::new(color);
                self.grid[target_row as usize][col] = Some(gem);
                moves.push(FallMove {
                    from_row: target_row - missing,
                    to: Pos::new(target_row as usize, col),
                    gem,
                    is_new: true,
                });
            }
        }
        moves
    }

    pub fn has_moves(&self) -> bool {
        self.find_hint_ranked().is_some()
    }

    /// Returns a legal move, preferring swaps that produce power gems.
    pub fn find_hint(&self) -> Option<(Pos, Pos)> {
        self.find_hint_ranked().map(|(a, b, _)| (a, b))
    }

    pub fn find_hint_ranked(&self) -> Option<(Pos, Pos, i32)> {
        let mut best: Option<(Pos, Pos, i32)> = None;
        for r in 0..N {
            for c in 0..N {
                let a = Pos::new(r, c);
                if self.gem(a).is_none() {
                    continue;
                }
                for (dr, dc) in [(0i32, 1i32), (1, 0)] {
                    let Some(b) = offset_pos(a, dr, dc) else {
                        continue;
                    };
                    if self.gem(b).is_none() {
                        continue;
                    }
                    let score = self.swap_value(a, b);
                    if score > 0 && best.map(|(_, _, s)| score > s).unwrap_or(true) {
                        best = Some((a, b, score));
                    }
                }
            }
        }
        best
    }

    fn swap_value(&self, a: Pos, b: Pos) -> i32 {
        let ga = self.gem(a).unwrap();
        let gb = self.gem(b).unwrap();
        if ga.special == Special::Hyper || gb.special == Special::Hyper {
            return 100;
        }
        let mut trial = self.clone();
        trial.swap(a, b);
        let groups = trial.find_matches(Some(b));
        if groups.is_empty() {
            0
        } else {
            let mut score = groups.iter().map(|g| g.cells.len() as i32).sum();
            score += groups
                .iter()
                .map(|g| match g.special {
                    Special::Hyper => 12,
                    Special::Star => 8,
                    Special::Flame => 4,
                    _ => 0,
                })
                .sum::<i32>();
            score
        }
    }

    /// Fisher-Yates shuffle of every gem already on the board, preserving power gems.
    pub fn shuffle(&mut self, rng: &mut Rng) -> bool {
        let gems: Vec<Gem> = Self::all_positions().filter_map(|p| self.gem(p)).collect();
        for _ in 0..200 {
            let mut bag = gems.clone();
            rng.shuffle(&mut bag);
            let mut idx = 0;
            for r in 0..N {
                for c in 0..N {
                    self.grid[r][c] = Some(bag[idx]);
                    idx += 1;
                }
            }
            if self.find_matches(None).is_empty() && self.has_moves() {
                return true;
            }
        }
        false
    }

    pub fn any_special(&self) -> bool {
        Self::all_positions().any(|p| {
            self.gem(p)
                .map(|g| g.special != Special::None && g.special != Special::Clock)
                .unwrap_or(false)
        })
    }
}

fn offset_pos(p: Pos, dr: i32, dc: i32) -> Option<Pos> {
    let r = p.row as i32 + dr;
    let c = p.col as i32 + dc;
    if r >= 0 && r < N as i32 && c >= 0 && c < N as i32 {
        Some(Pos::new(r as usize, c as usize))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(ch: char) -> GemColor {
        match ch {
            'R' => GemColor::Ruby,
            'O' => GemColor::Topaz,
            'Y' => GemColor::Citrine,
            'G' => GemColor::Emerald,
            'B' => GemColor::Sapphire,
            'P' => GemColor::Amethyst,
            'W' => GemColor::Diamond,
            _ => panic!("bad color"),
        }
    }

    fn from_rows(rows: [&str; N]) -> Board {
        let mut board = Board::new();
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch != '.' {
                    board.grid[r][c] = Some(Gem::new(color(ch)));
                }
            }
        }
        board
    }

    fn fill_noise(board: &mut Board, rng: &mut Rng) {
        for p in Board::all_positions() {
            if board.gem(p).is_none() {
                board.set(p, Some(Gem::new(GemColor::from_index(rng.below(7)))));
            }
        }
    }

    fn checkerboard() -> Board {
        // A 7-color diagonal weave: no runs of three in any direction.
        let mut board = Board::new();
        for r in 0..N {
            for c in 0..N {
                board.grid[r][c] = Some(Gem::new(GemColor::from_index((r * 3 + c) % 7)));
            }
        }
        board
    }

    #[test]
    fn initial_board_is_stable_and_has_moves() {
        for seed in 0..50 {
            let mut rng = Rng::new(seed);
            let board = Board::new_random(&mut rng);
            assert!(board.is_full());
            assert!(
                board.find_matches(None).is_empty(),
                "seed {seed} has matches"
            );
            assert!(board.has_moves(), "seed {seed} has no moves");
        }
    }

    #[test]
    fn finds_three_and_four_runs() {
        let board = from_rows([
            "RRR.....", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        let groups = board.find_matches(None);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].cells.len(), 3);
        assert_eq!(groups[0].special, Special::None);

        let board = from_rows([
            "RRRR....", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        let groups = board.find_matches(None);
        assert_eq!(groups[0].special, Special::Flame);
    }

    #[test]
    fn finds_vertical_four_and_five() {
        let board = from_rows([
            "R.......", "R.......", "R.......", "R.......", "........", "........", "........",
            "........",
        ]);
        let groups = board.find_matches(None);
        assert_eq!(groups[0].special, Special::Flame);
        assert_eq!(groups[0].origin, Pos::new(2, 0));

        let board = from_rows([
            "R.......", "R.......", "R.......", "R.......", "R.......", "........", "........",
            "........",
        ]);
        let groups = board.find_matches(None);
        assert_eq!(groups[0].special, Special::Hyper);
        assert_eq!(groups[0].origin, Pos::new(2, 0));
    }

    #[test]
    fn l_shape_makes_star() {
        let board = from_rows([
            "RRR.....", "R.......", "R.......", "........", "........", "........", "........",
            "........",
        ]);
        let groups = board.find_matches(None);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].special, Special::Star);
        assert_eq!(groups[0].origin, Pos::new(0, 0));
        assert_eq!(groups[0].cells.len(), 5);
    }

    #[test]
    fn resolve_spawns_special_and_clears_cells() {
        let mut board = from_rows([
            "RRRR....", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        let res = board.resolve_matches(Some(Pos::new(0, 1))).unwrap();
        assert_eq!(res.created.len(), 1);
        assert_eq!(res.created[0].0, Pos::new(0, 1));
        assert_eq!(res.created[0].1.special, Special::Flame);
        assert_eq!(res.cleared.len(), 3);
        assert_eq!(board.gem(Pos::new(0, 1)).unwrap().special, Special::Flame);
        assert!(board.gem(Pos::new(0, 0)).is_none());
    }

    #[test]
    fn flame_detonates_three_by_three() {
        let mut board = checkerboard();
        board.grid[2][1] = Some(Gem::new(GemColor::Topaz));
        board.grid[2][2] = Some(Gem::special(GemColor::Ruby, Special::Flame));
        board.grid[2][3] = Some(Gem::new(GemColor::Ruby));
        board.grid[2][4] = Some(Gem::new(GemColor::Ruby));
        board.grid[2][5] = Some(Gem::new(GemColor::Sapphire));
        let res = board.resolve_matches(None).unwrap();
        assert!(res.fired.iter().any(|(_, s)| *s == Special::Flame));
        // 3x3 blast centered on (2,2).
        assert!(res.cleared.contains(&Pos::new(1, 1)));
        assert!(res.cleared.contains(&Pos::new(3, 3)));
    }

    #[test]
    fn star_clears_row_and_column() {
        let mut board = checkerboard();
        board.grid[3][0] = Some(Gem::new(GemColor::Ruby));
        board.grid[3][1] = Some(Gem::special(GemColor::Ruby, Special::Star));
        board.grid[3][2] = Some(Gem::new(GemColor::Ruby));
        board.grid[3][3] = Some(Gem::new(GemColor::Topaz));
        board.grid[2][1] = Some(Gem::new(GemColor::Topaz));
        board.grid[4][1] = Some(Gem::new(GemColor::Topaz));
        board.grid[2][0] = Some(Gem::new(GemColor::Sapphire));
        board.grid[4][0] = Some(Gem::new(GemColor::Sapphire));
        board.grid[2][2] = Some(Gem::new(GemColor::Emerald));
        board.grid[4][2] = Some(Gem::new(GemColor::Emerald));
        let res = board.resolve_matches(None).unwrap();
        assert!(res.fired.iter().any(|(_, s)| *s == Special::Star));
        for c in 0..N {
            assert!(res.cleared.contains(&Pos::new(3, c)));
        }
        assert!(res.cleared.contains(&Pos::new(0, 1)));
        assert!(res.cleared.contains(&Pos::new(7, 1)));
    }

    #[test]
    fn hyper_swap_clears_color() {
        let mut board = from_rows([
            "RRR.....", "R.......", "R.......", "........", "........", "........", "........",
            "........",
        ]);
        // Clear an otherwise matching setup.
        board.grid[0][1] = Some(Gem::new(GemColor::Emerald));
        board.grid[0][2] = Some(Gem::new(GemColor::Emerald));
        board.grid[1][0] = Some(Gem::new(GemColor::Emerald));
        board.grid[2][0] = Some(Gem::new(GemColor::Emerald));
        board.grid[0][0] = Some(Gem::special(GemColor::Amethyst, Special::Hyper));
        board.grid[0][3] = Some(Gem::new(GemColor::Ruby));
        let res = board.hyper_swap(Pos::new(0, 0), Pos::new(0, 3)).unwrap();
        assert!(res.cleared.contains(&Pos::new(0, 3)));
        assert!(res.cleared.contains(&Pos::new(0, 0)));
        assert_eq!(res.cleared.len(), 2);
    }

    #[test]
    fn double_hyper_clears_board() {
        let mut board = checkerboard();
        board.grid[0][0] = Some(Gem::special(GemColor::Amethyst, Special::Hyper));
        board.grid[0][1] = Some(Gem::special(GemColor::Amethyst, Special::Hyper));
        let res = board.hyper_swap(Pos::new(0, 0), Pos::new(0, 1)).unwrap();
        assert_eq!(res.cleared.len(), N * N);
    }

    #[test]
    fn collapse_fills_board_and_moves_down() {
        let mut board = from_rows([
            "........", "........", "........", "R.......", "G.......", "B.......", "Y.......",
            "O.......",
        ]);
        board.grid[7][0] = None;
        let mut rng = Rng::new(7);
        let moves = board.collapse(&mut rng);
        assert!(board.is_full());
        assert_eq!(
            board.gem(Pos::new(7, 0)).map(|g| g.color),
            Some(GemColor::Citrine)
        );
        assert!(moves.iter().any(|m| m.is_new));
    }

    #[test]
    fn shuffle_preserves_gems_and_playability() {
        let mut rng = Rng::new(99);
        let mut board = Board::new_random(&mut rng);
        let before = board.count_gems();
        assert!(board.shuffle(&mut rng));
        assert_eq!(board.count_gems(), before);
        assert!(board.find_matches(None).is_empty());
        assert!(board.has_moves());
    }

    #[test]
    fn hint_is_a_legal_move() {
        let mut rng = Rng::new(3);
        let board = Board::new_random(&mut rng);
        let (a, b) = board.find_hint().unwrap();
        assert!(a.is_adjacent(b));
        let mut trial = board.clone();
        trial.swap(a, b);
        assert!(!trial.find_matches(Some(b)).is_empty());
    }

    #[test]
    fn clock_is_counted_when_cleared() {
        let mut board = from_rows([
            "RRR.....", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        board.grid[0][1] = Some(Gem::special(GemColor::Ruby, Special::Clock));
        let res = board.resolve_matches(None).unwrap();
        assert_eq!(res.clocks_cleared, 1);
    }

    #[test]
    fn initial_fill_helper_compiles() {
        let mut rng = Rng::new(11);
        let mut board = Board::new();
        fill_noise(&mut board, &mut rng);
        assert!(board.is_full());
    }
}
