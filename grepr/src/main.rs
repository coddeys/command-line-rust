use anyhow::Result;
use regex::Regex;
use clap::{builder::PossibleValue, ArgAction, Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "Grepr")]
#[command(version = "0.1.0")]
#[command(about = "Rust Grep", long_about = None)]
pub struct Cli {
    /// Seach patterns
    #[arg()]
    pattern: String,

    /// Seach paths
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// Field delimiter
    #[arg(short, long, value_name = "DELIMITER", default_value = "\t")]
    delimiter: String,

    /// Count occurrences
    #[arg(short, long, value_name = "COUNT")]
    count: bool,

    /// Insensitive occurrences
    #[arg(short, long, value_name = "INSENSITIVE")]
    insensitive: bool,

    /// Ivert occurrences
    #[arg(short('v'), long("ivert-match"), value_name = "IVERT")]
    ivert: bool,

    /// Recursive occurrences
    #[arg(short, long, value_name = "RECURSIVE")]
    recursive: bool,
}


#[derive(Debug)]
pub struct Config {
    pattern: Regex,
    files: Vec<String>,
    recursive: bool,
    count: bool,
    invert_match: bool,
}

fn run(args: Cli) -> Result<()> {
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
