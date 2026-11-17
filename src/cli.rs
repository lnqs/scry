use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about)]
pub struct Args {
    pub image: PathBuf,
}

pub fn parse() -> Args {
    Args::parse()
}
