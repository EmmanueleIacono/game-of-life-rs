use clap::Parser;

#[derive(Parser)]
#[command(about = "A terminal Conway's Game of Life")]
pub struct Args {
    /// Grid width
    #[arg(short, long, default_value_t = 60)]
    pub width: usize,

    /// Grid height
    #[arg(long, default_value_t = 60)]
    pub height: usize,

    /// Number of random seed clusters
    #[arg(short, long, default_value_t = 35)]
    pub seeds: usize,

    /// Delay between generation, in milliseconds
    #[arg(short, long, default_value_t = 100)]
    pub delay_ms: u64,
}
