use clap::{builder::PossibleValue, ArgAction, Parser, ValueEnum};
use color_eyre::Result;
use regex::Regex;
use std::fs::File;
use std::{ops::Range};
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Parser, Debug)]
#[command(name = "Cutr")]
#[command(version = "0.1.0")]
#[command(about = "Rust Cut", long_about = None)]
pub struct Cli {
    /// Seach paths
    #[arg(default_value = "-")]
    paths: Vec<PathBuf>,

    /// Field delimiter
    #[arg(short, long, value_name = "DELIMITER", default_value = "\t")]
    delimiter: String,

    /// Entry type
    #[arg(short('e'),
        long("type"),
        value_name = "Type",
        value_enum,
        action(ArgAction::Append),
        num_args(0..)
    )]
    extract: Vec<EntryType>,
}

#[derive(Debug)]
pub enum Extract {
    Fields(PositionList),
    Bytes(PositionList),
    Chars(PositionList),
}

type PositionList = Vec<Range<usize>>;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Parser)]
enum EntryType {
    File,
    Dir,
    Link,
}

impl ValueEnum for EntryType {
    fn value_variants<'a>() -> &'a [Self] {
        &[EntryType::Dir, EntryType::File, EntryType::Link]
    }

    fn to_possible_value<'a>(&self) -> Option<PossibleValue> {
        Some(match self {
            EntryType::Dir => PossibleValue::new("d"),
            EntryType::File => PossibleValue::new("f"),
            EntryType::Link => PossibleValue::new("l"),
        })
    }
}

#[derive(Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn run(cli: Cli) -> Result<()> {
    eprintln!("{:?}", cli);
    
    Ok(())
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
