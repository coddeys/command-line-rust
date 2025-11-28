use crate::TakeValue::*;
use anyhow::{anyhow, bail, Result};
use clap::{ArgAction, Parser};
use once_cell::sync::OnceCell;
use regex::Regex;
use std::fs::{File, metadata};
use std::io::{BufRead, BufReader};
    
#[derive(Debug, PartialEq)]
enum TakeValue {
    PlusZero,
    TakeNum(i64),
}

static NUM_RE: OnceCell<Regex> = OnceCell::new();

#[derive(Parser, Debug)]
#[command(name = "tailr")]
#[command(version = "0.0.1")]
pub struct Cli {
    /// Input file(s)
    #[arg()]
    files: Vec<String>,

    /// Number of lines
    #[arg(short('d'), long, default_value = "10")]
    lines: String,

    /// Number of bytes
    #[arg(short('c'), long)]
    bytes: Option<String>,

    /// Supress headers
    #[arg(short, long, action(ArgAction::SetTrue))]
    quiet: bool,
}

fn count_lines_bytes(filename: &str) -> Result<(i64, i64)> {
    let metadata = metadata(filename)?;
    let file_size: i64 = metadata.len().try_into()?;
    let files = BufReader::new(File::open(filename)?);
    let l: i64 = files.lines().count().try_into()?;
    Ok((l,file_size))
}

fn print_lines(
    mut file: impl BufRead,
    num_lines: &TakeValue,
    total_lines: i64,
) -> Result<()> {
    unimplemented!();
}

fn get_start_index(take_val: &TakeValue, total: i64) -> Option<u64> {
 unimplemented!();
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    for filename in cli.files {
        match File::open(&filename) {
            Err(err) => eprintln!("{}: {}", filename, err),
            Ok(_) => {
                let (lines, bytes) = count_lines_bytes(&filename)?;
                println!("Opened {} , {}", lines, bytes);
                println!("Opened {}", filename);
            },
        }
    }

    Ok(())
}

// --------------------------------------------------
fn parse_num(val: String) -> Result<TakeValue> {
    let num_re = NUM_RE.get_or_init(|| Regex::new(r"^([+-])?(\d+)$").unwrap());

    match num_re.captures(&val) {
        Some(caps) => {
            let sign = caps.get(1).map_or("-", |m| m.as_str());
            let signed_num = format!("{sign}{}", caps.get(2).unwrap().as_str());

            if let Ok(num) = signed_num.parse() {
                if sign == "+" && num == 0 {
                    Ok(PlusZero)
                } else {
                    Ok(TakeNum(num))
                }
            } else {
                bail!(val)
            }
        }
        _ => bail!(val),
    }
}
