use rand::RngExt;
use std::{
    thread,
    time::Duration
};

mod grid;
use grid::{
    Cell,
    Grid
};

fn seed_grid(grid: &mut Grid, seed_count: i32) {
    let width = grid.width() as i32;
    let height = grid.height() as i32;

    for _ in 0..seed_count {
        // seeding within the "inner two quarters" of the grid
        let x: i32 = rand::rng().random_range((width / 4)..(width - (width / 4)));
        let y: i32 = rand::rng().random_range((height / 4)..(height - (height / 4)));

        // seeding small 2x2 "corner" shapes
        // 1 1
        // 1 0
        grid.set(x as usize, y as usize, Cell::Alive);
        grid.set(x as usize, (y + 1) as usize, Cell::Alive);
        grid.set((x + 1) as usize, y as usize, Cell::Alive);
    }
}

fn render(grid: &Grid) {
    for y in 0..grid.height() as i32 {
        let mut points: Vec<String> = vec![];
        for x in 0..grid.width() as i32 {
            points.push(
                if grid.get(x, y) == Cell::Alive {
                    "#".to_string()
                } else {
                    ".".to_string()
                }
            );
        }

        println!("{}", points.join(" "));
    }
}

fn main() {
    let grid_base: usize = 60;
    let mut grid: Grid = Grid::new(grid_base, grid_base);

    seed_grid(&mut grid, 35);
    render(&grid);

    let mut generation: i32 = 0;
    loop {
        grid = grid.step();
        generation += 1;

        // clear the terminal at every new grid generation
        print!("{esc}[2J{esc}[1;1H", esc = 27 as char); // OS-agnostic clear command
        render(&grid);

        println!("Generation: {generation}");
        println!("Population: {}", grid.population());

        // time delay until next generation print
        let millis: Duration = Duration::from_millis(100);
        thread::sleep(millis);
    }
}
