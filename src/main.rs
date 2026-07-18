use std::collections::HashMap;

fn main() {
    let mut grid: HashMap<String, i32> = Default::default();
    let grid_base: i32 = 60;

    grid = seed_grid(grid_base, grid);

    print(grid_base, grid);

    let mut generation: i32 = 0;
    loop {}
}

fn seed_grid(grid_base: i32, grid: HashMap<String, i32>) -> HashMap<String, i32> {
    todo!();
}

fn print(grid_base: i32, grid: HashMap<String, i32>) {
    todo!();
}
