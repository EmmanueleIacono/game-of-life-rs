use crate::grid::{Cell, Grid};

pub fn render(grid: &Grid) {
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
