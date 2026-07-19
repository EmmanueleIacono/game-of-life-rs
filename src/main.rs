mod cli;
mod grid;
mod render;

use clap::Parser;
use ctrlc::set_handler;
use std::{
    process,
    thread,
    time::Duration
};

use cli::Args;
use grid::Grid;
use render::{
    init_screen,
    render
};

use crate::render::restore_screen;

fn main() {
    let args = Args::parse();

    let mut grid: Grid = Grid::new(args.width, args.height);
    grid.seed_random(args.seeds);

    init_screen();

    // setting up the Ctrl+C handler
    set_handler(move || {
        restore_screen(); // clean up the terminal screen
        process::exit(0); // explicitly exit the program successfully (status code 0)
    })
    .expect("Error setting Ctrl+C handler");

    let mut buf = String::new();
    let mut generation: i32 = 0;

    loop {
        grid = grid.step();
        generation += 1;

        render(&grid, &mut buf);

        println!("Generation: {generation}");
        println!("Population: {}", grid.population());

        // time delay until next generation print
        let millis: Duration = Duration::from_millis(args.delay_ms);
        thread::sleep(millis);
    }
}
