use clap::Parser;
use std::path::PathBuf;

/// Terminal image viewer
#[derive(Debug, Parser)]
#[command(name = "scry", version, about)]
pub struct Args {
    /// Directory or image file to open
    #[arg(default_value = ".")]
    pub path: PathBuf,
}

pub fn parse() -> Args {
    Args::parse()
}
