pub const SPEEDS: &[u64] = &[500, 250, 120, 60, 30, 15, 5];
pub const DEFAULT_SPEED_IDX: usize = 2;

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Edit,
    Run,
}

pub struct App {
    pub cells: Vec<Vec<bool>>,
    pub width: usize,
    pub height: usize,
    pub mode: Mode,
    pub generation: u64,
    pub speed_idx: usize,
}

impl App {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            cells: vec![vec![false; width]; height],
            width,
            height,
            mode: Mode::Edit,
            generation: 0,
            speed_idx: DEFAULT_SPEED_IDX,
        }
    }

    pub fn tick_ms(&self) -> u64 {
        SPEEDS[self.speed_idx]
    }

    pub fn speed_up(&mut self) {
        if self.speed_idx + 1 < SPEEDS.len() {
            self.speed_idx += 1;
        }
    }

    pub fn slow_down(&mut self) {
        self.speed_idx = self.speed_idx.saturating_sub(1);
    }

    pub fn toggle(&mut self, col: usize, row: usize) {
        if row < self.height && col < self.width {
            self.cells[row][col] = !self.cells[row][col];
        }
    }

    pub fn step(&mut self) {
        let mut next = vec![vec![false; self.width]; self.height];
        for r in 0..self.height {
            for c in 0..self.width {
                let alive = self.cells[r][c];
                let n = self.count_neighbors(r, c);
                next[r][c] = matches!((alive, n), (true, 2) | (true, 3) | (false, 3));
            }
        }
        self.cells = next;
        self.generation += 1;
    }

    pub fn clear(&mut self) {
        self.cells = vec![vec![false; self.width]; self.height];
        self.generation = 0;
    }

    fn count_neighbors(&self, row: usize, col: usize) -> u8 {
        let mut count = 0u8;
        let r = row as isize;
        let c = col as isize;
        for dr in -1..=1isize {
            for dc in -1..=1isize {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r + dr;
                let nc = c + dc;
                if nr >= 0
                    && nr < self.height as isize
                    && nc >= 0
                    && nc < self.width as isize
                    && self.cells[nr as usize][nc as usize]
                {
                    count += 1;
                }
            }
        }
        count
    }
}
