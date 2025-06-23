use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    numbers_lines: bool,
    number_nonblank_lines: bool,
}

#[derive(Parser, Debug)]
#[command(name = "Catr")]
#[command(version = "0.1.0")]
#[command(about = "Rust cat", long_about = None)]
pub struct Cli {
    #[arg(default_values_t = ["-".to_string()])]
    files: Vec<String>,

    #[arg(short, long)]
    numbers_lines: bool,

    #[arg(short = 'b', long)]
    number_nonblank_lines: bool,
}

pub fn get_args() -> Result<Config> {
    let cli = Cli::parse();
    let files = cli.files;
    let numbers_lines = cli.numbers_lines;
    let number_nonblank_lines = cli.number_nonblank_lines;

    Ok(Config {
        files,
        numbers_lines,
        number_nonblank_lines,
    })
}

fn open(path: &str) -> Result<Box<dyn BufRead>> {
    match path {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(path)?))),
    }
}

// fn read(numbers_lines: bool, buf: &mut dyn BufRead) -> () {
//     for (i, line) in buf.lines().enumerate() {
//         let n = i + 1;
//         match line {
//             Err(ref err) => eprint!("Failed to read {:?}: {}", line, err),
//             Ok(l) => {
//                 if numbers_lines {
//                     println!("    {n} {l}")
//                 } else {
//                     println!("{l}")
//                 }
//             }
//         }
//     }
// }

pub fn run(config: Config) -> Result<()> {
    for x in config.files {
        match open(&x) {
            Err(err) => eprint!("Failed to open {}: {}", x, err),
            Ok(buf) => {
                let mut last_num = 0;
                for (i, line) in buf.lines().enumerate() {
                    let l = line?;
                    if config.numbers_lines {
                        println!("{:>6}\t{}", i + 1, l);
                    } else if config.number_nonblank_lines {
                        if !l.is_empty() {
                            last_num += 1;
                            println!("{:>6}\t{}", last_num, l);
                        } else {
                            println!();
                        }
                    } else {
                        println!("{}", l)
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = get_args().and_then(run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
