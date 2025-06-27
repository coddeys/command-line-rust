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

    loop {
        let mut uniq: (u64, String) = (0, String::new());
        let line_bytes = file.read_line(&mut line)?;
        uniq = (uniq.0 + 1, line.clone());
        if line_bytes == 0 {
            break;
        }
        match cli.out_file {
            Some(ref path) => {
                let mut out_file = File::create_buffered(path)?;
                if cli.count {
                    write!(&mut out_file, "{:>4} {}", uniq.0, uniq.1)?;
                } else {
                    write!(&mut out_file, "{}", uniq.1)?;
                }

                out_file.flush()?;
            }
            None => {
                if cli.count {
                    print!("{:>4} {}", uniq.0, uniq.1);
                } else {
                    print!("{}", uniq.1);
                }
            }
        }

        line.clear();
    }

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
