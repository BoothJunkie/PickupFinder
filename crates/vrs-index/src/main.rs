use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "vrs-index")]
#[command(about = "VORendersSearch audio indexer", long_about = None)]
struct Args {
    /// Root directory to index
    #[arg(long, env = "VRS_ROOT", default_value = "/Users/delgaudm/Dropbox/VO Renders")]
    root: String,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Run once and exit (don't watch)
    #[arg(long)]
    once: bool,
}

fn main() -> Result<()> {
    let _args = Args::parse();
    println!("vrs-index placeholder");
    Ok(())
}
