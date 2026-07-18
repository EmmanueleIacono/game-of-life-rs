use rand::{Rng, RngExt};
use std::collections::HashMap;

fn seed_grid(grid_base: i32, mut grid: HashMap<String, i32>) -> HashMap<String, i32> {
    for _ in 0..35 { // this random seed runs 35 times
        // seeding within the "inner two quarters" of the grid
        let x: i32 = rand::rng().random_range((grid_base / 4)..(grid_base - (grid_base / 4)));
        let y: i32 = rand::rng().random_range((grid_base / 4)..(grid_base - (grid_base / 4)));

        // seeding small 2x2 "corner" shapes
        // 1 1
        // 1 0
        grid.insert(format!("{}:{}", x, y), 1);
        grid.insert(format!("{}:{}", x, y + 1), 1);
        grid.insert(format!("{}:{}", x + 1, y), 1);

        // "emptying" the neighboring cells and storing them in memory, too
        for coord in neighbor_coords(x, y) {
            if !grid.contains_key(&coord) {
                grid.insert(coord, 0);
            }
        }

        for coord in neighbor_coords(x, y + 1) {
            if !grid.contains_key(&coord) {
                grid.insert(coord, 0);
            }
        }

        for coord in neighbor_coords(x + 1, y) {
            if !grid.contains_key(&coord) {
                grid.insert(coord, 0);
            }
        }
    }

    return grid;
}

fn neighbor_coords(x: i32, y: i32) -> Vec<String> {
    let mut coords: Vec<String> = vec![];
    // horizontal neighbors
    coords.push(format!("{}:{}", x + 1, y));
    coords.push(format!("{}:{}", x - 1, y));
    // vertical neighbors
    coords.push(format!("{}:{}", x, y + 1));
    coords.push(format!("{}:{}", x, y - 1));
    // diagonal neighbors
    coords.push(format!("{}:{}", x + 1, y + 1));
    coords.push(format!("{}:{}", x + 1, y - 1));
    coords.push(format!("{}:{}", x - 1, y - 1));
    coords.push(format!("{}:{}", x - 1, y + 1));
    return coords;
}

fn print(grid_base: i32, grid: HashMap<String, i32>) {
    todo!();
}

fn main() {
    let mut grid: HashMap<String, i32> = Default::default();
    let grid_base: i32 = 60;

    grid = seed_grid(grid_base, grid);

    print(grid_base, grid);

    let mut generation: i32 = 0;
    loop {}
}
