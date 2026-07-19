use rand::RngExt;
use std::{
    collections::HashMap,
    thread,
    time::{
        self,
        Duration
    }
};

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

fn print(grid_base: i32, grid: &HashMap<String, i32>) {
    for y in 0..grid_base {
        let mut points: Vec<String> = vec![];
        for x in 0..grid_base {
            let key: String = format!("{x}:{y}");
            if !grid.contains_key(&key) || grid[&key] == 0 {
                points.push(".".to_string());
            } else {
                points.push("#".to_string());
            }
        }

        let line: String = points.join(" ");
        println!("{line}");
    }
}

fn main() {
    let mut grid: HashMap<String, i32> = Default::default();
    let grid_base: i32 = 60;

    grid = seed_grid(grid_base, grid);

    print(grid_base, &grid);

    let mut generation: i32 = 0;
    loop {
        let mut new_grid: HashMap<String, i32> = Default::default();
        let keys: Vec<&String> = grid.keys().collect();

        for key in keys {
            let val: i32 = grid[key];
            let xy: Vec<i32> = key
                .split(":")
                .map(
                    |k| k
                        .to_string()
                        .parse::<i32>()
                        .unwrap()
                    )
                .collect();
            let (x, y) = (xy[0], xy[1]);
            let mut population: i32 = 0;
            let nb_coords: Vec<String> = neighbor_coords(x, y);
            for coord in &nb_coords {
                if grid.contains_key(coord) {
                    population += grid[coord]; // sum of all "alive" (1) neighboring cells
                }
            }

            // rule #2
            if val == 1 && (population == 2 || population == 3) {
                new_grid.insert(key.clone(), 1);
                for coord in &nb_coords {
                    if !new_grid.contains_key(coord) {
                        new_grid.insert(coord.clone(), 0);
                    }
                }
            }

            // rule #4
            if val == 0 && population == 3 {
                new_grid.insert(key.clone(), 1);
                for coord in &nb_coords {
                    if !new_grid.contains_key(coord) {
                        new_grid.insert(coord.clone(), 0);
                    }
                }
            }

            // rules #1 & #3 do not need to be implemented:
            // all cells for the next generation are dead by default;
            // we only calculate those that need to be alive (rules #2 & #4)
        }

        grid = new_grid.clone();
        generation += 1;

        // clear the terminal at every new grid generation
        print!("{esc}[2J{esc}[1;1H", esc = 27 as char); // OS-agnostic clear command
        print(grid_base, &grid);

        let total_population: i32 = new_grid.values().sum();
        println!("Generation: {generation}");
        println!("Population: {total_population}");

        // time delay until next generation print
        let millis: Duration = time::Duration::from_millis(100);
        thread::sleep(millis);
    }
}
