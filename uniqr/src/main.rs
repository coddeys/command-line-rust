#![feature(file_buffered)]
use clap::Parser;
use color_eyre::{eyre::eyre, Result};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use thiserror::Error;

#[derive(Parser, Debug)]
#[command(name = "Uniqr")]
#[command(version = "0.1.0")]
#[command(about = "Rust Uniq", long_about = None)]
pub struct Cli {
    /// Input file
    #[arg(default_value = "-", value_name = "IN_FILE")]
    in_file: String,

    /// Output file
    #[arg(value_name = "OUT_FILE")]
    out_file: Option<String>,

    /// Show counts
    #[arg(short('c'), long, default_value_t = false)]
    count: bool,
}

#[derive(Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn run(cli: Cli) -> Result<()> {
    let mut file = open(&cli.in_file).map_err(|e| eyre!("{}: {e}", cli.in_file))?;

    let mut line = String::new();
    let mut uniq: (u64, String) = (0, String::new());

    let mut out_file: Box<dyn Write> = match &cli.out_file {
        Some(out_name) => Box::new(File::create(out_name)?),
        _ => Box::new(io::stdout()),
    };

    let mut print = |num: u64, text: &str| -> Result<()> {
        if num > 0 {
            if cli.count {
                write!(out_file, "{num:>4} {text}")?;
            } else {
                write!(out_file, "{text}")?;
            }
        };
        Ok(())
    };

    let mut line = String::new();
    let mut previous = String::new();
    let mut count: u64 = 0;

    loop {
        let bytes = file.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }

        if line.trim_end() != previous.trim_end() {
            print(count, &previous)?;
            previous = line.clone();
            count = 0;
        }

        count += 1;
        line.clear();
    }
    print(count, &previous)?;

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
