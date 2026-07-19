mod cli;
mod grid;
mod render;

use clap::Parser;
use rand::RngExt;
use std::{
    thread,
    time::Duration
};

use cli::Args;
use grid::{
    Cell,
    Grid
};
use render::{
    clear_screen,
    render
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

fn main() {
    let args = Args::parse();

    let mut grid: Grid = Grid::new(args.width, args.height);

    seed_grid(&mut grid, args.seeds);
    render(&grid);

    let mut generation: i32 = 0;
    loop {
        grid = grid.step();
        generation += 1;

        // clear the terminal at every new grid generation
        clear_screen();
        render(&grid);

        println!("Generation: {generation}");
        println!("Population: {}", grid.population());

        // time delay until next generation print
        let millis: Duration = Duration::from_millis(args.delay_ms);
        thread::sleep(millis);
    }
}
