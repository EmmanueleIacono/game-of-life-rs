use std::io::{self, Write};

use crate::grid::{Cell, Grid};

pub fn render(grid: &Grid, buf: &mut String) {
    buf.clear();
    buf.push_str("\x1B[H"); // cursor home, no clear

    for y in 0..grid.height() as i32 {
        for x in 0..grid.width() as i32 {
            buf.push(
                if grid.get(x, y) == Cell::Alive {
                    '#'
                } else {
                    '.'
                }
            );
            buf.push(' ');
        }
        buf.push_str("\x1B[K\n"); // clear to end of line, then new line

        let stdout = io::stdout();
        let mut handle = stdout.lock();
        handle.write_all(buf.as_bytes()).expect("Failed to write to stdout");
        handle.flush().expect("Failed to flush stdout");
    }
}

pub fn init_screen() {
    print!("\x1B[2J\x1B[?25l"); // clear once, hide cursor
    io::stdout().flush().unwrap();
}

pub fn restore_screen() {
    print!("\x1B[?25h"); // show cursor again
    io::stdout().flush().unwrap();
}
