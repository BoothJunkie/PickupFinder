use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "vorsearch")]
#[command(about = "Search VORendersSearch index", long_about = None)]
struct Args {
    /// Search query
    query: Vec<String>,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Maximum results
    #[arg(long, default_value = "25")]
    limit: usize,

    /// Output as JSON Lines
    #[arg(long)]
    json: bool,
}

fn main() -> Result<()> {
    let _args = Args::parse();
    println!("vorsearch placeholder");
    Ok(())
}
