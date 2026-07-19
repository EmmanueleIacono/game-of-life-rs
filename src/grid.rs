use rand::RngExt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Alive,
    Dead,
}

pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, cells: vec![Cell::Dead; width * height] }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: i32, y: i32) -> Cell {
        // "toroidal" wraparound, so patterns don't just die at the edges
        let x = x.rem_euclid(self.width as i32) as usize;
        let y = y.rem_euclid(self.height as i32) as usize;

        self.cells[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        self.cells[y * self.width + x] = cell;
    }

    fn alive_neighbors(&self, x: i32, y: i32) -> u8 {
        const OFFSETS: [(i32, i32); 8] = [
            (-1, -1), // top-left nb
            (0, -1), // top nb
            (1, -1), // top-right nb
            (-1, 0), // left nb
            (1, 0), // right nb
            (-1, 1), // bottom-left nb
            (0, 1), // bottom nb
            (1, 1), // bottom-right nb
        ];

        OFFSETS
            .iter()
            .filter(|(dx, dy)| self.get(x + dx, y + dy) == Cell::Alive)
            .count() as u8
    }

    pub fn step(&self) -> Grid {
        let mut next = Grid::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let alive = self.get(x as i32, y as i32)  == Cell::Alive;
                let n = self.alive_neighbors(x as i32, y as i32);
                let next_state = matches!((alive, n), (true, 2) | (true, 3) | (false, 3)); // checking for rules #2 & #4
                next.set(
                    x,
                    y,
                    if next_state {
                        Cell::Alive
                    } else {
                        Cell::Dead
                    }
                );
            }
        }

        next
    }

    pub fn population(&self) -> usize {
        self.cells
            .iter()
            .filter(|&&c| c == Cell::Alive)
            .count()
    }

    pub fn seed_random(&mut self, seed_count: usize) {
        let mut rng = rand::rng();

        let width = self.width() as i32;
        let height = self.height() as i32;

        for _ in 0..seed_count {
            // seeding within the "inner two quarters" of the grid
            let x: i32 = rng.random_range((width / 4)..(width - (width / 4)));
            let y: i32 = rng.random_range((height / 4)..(height - (height / 4)));

            // seeding small 2x2 "corner" shapes
            // 1 1
            // 1 0
            self.set(x as usize, y as usize, Cell::Alive);
            self.set(x as usize, (y + 1) as usize, Cell::Alive);
            self.set((x + 1) as usize, y as usize, Cell::Alive);
        }
    }
}
