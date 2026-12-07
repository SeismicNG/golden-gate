// src/main.rs
/*
 * Main executable for golden-gate
 */

use clap::Parser;
use golden-gate::{Result, run};

#[derive(Parser)]
#[command(version, about = "golden-gate - A Rust implementation")]
struct Cli {
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
    
    /// Input file path
    #[arg(short, long)]
    input: Option<String>,
    
    /// Output file path
    #[arg(short, long)]
    output: Option<String>,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    run(args.verbose, args.input, args.output)
}
