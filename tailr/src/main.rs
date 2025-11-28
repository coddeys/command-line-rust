use crate::TakeValue::*;
use anyhow::{anyhow, bail, Result};
use clap::{ArgAction, Parser};
use once_cell::sync::OnceCell;
use regex::Regex;
use std::fs::File;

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

fn main() -> Result<()> {
    let cli = Cli::parse();

    for filename in cli.files {
        match File::open(&filename) {
            Err(err) => eprintln!("{}: {}", filename, err),
            Ok(_) => println!("Opened {}", filename),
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
