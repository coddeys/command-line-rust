use clap::Parser;
use color_eyre::Result;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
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
    let mut file = open(&cli.in_file)?;
    let mut line = String::new();
    loop {
        let line_bytes = file.read_line(&mut line)?;
        if line_bytes == 0 {
            break;
        }
        println!("{}", line);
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
