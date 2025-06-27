use clap::Parser;
use color_eyre::Result;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Parser, Debug)]
#[command(name = "Wcr")]
#[command(version = "0.1.0")]
#[command(about = "Rust wc", long_about = None)]
pub struct Cli {
    /// Input file(s)
    #[arg(default_value = "-", value_name = "FILE")]
    files: Vec<String>,

    /// Show byte count
    #[arg(short('b'), long, default_value_t = true)]
    bytes: bool,

    /// Show line count
    #[arg(short('l'), long, default_value_t = true)]
    lines: bool,

    /// Show character count
    #[arg(short('m'), long)]
    chars: bool,

    /// Show word count
    #[arg(short('w'), long, default_value_t = true)]
    word: bool,
}

#[derive(Parser, Debug, PartialEq)]
pub struct FileInfo {
    num_lines: usize,
    num_words: usize,
    num_bytes: usize,
    num_chars: usize,
}

pub fn count(mut file: impl BufRead) -> Result<FileInfo> {
    let mut num_lines = 0;
    let mut num_words = 0;
    let mut num_bytes = 0;
    let mut num_chars = 0;
    let mut line = String::new();

    loop {
        let line_bytes = file.read_line(&mut line)?;
        if line_bytes == 0 {
            break;
        }
        num_bytes += line_bytes;
        num_lines += 1;
        num_words += line.split_whitespace().count();
        num_chars += line.chars().count();
        line.clear();
    }

    Ok(FileInfo {
        num_lines,
        num_words,
        num_bytes,
        num_chars,
    })
}

pub fn run(cli: Cli) -> Result<()> {
    let mut total_lines = 0;
    let mut total_words = 0;
    let mut total_bytes = 0;
    let mut total_chars = 0;

    for name in &cli.files {
        match open(&name) {
            Ok(file) => {
                if let Ok(info) = count(file) {
                    println!(
                        "{}{}{}{}{}",
                        format_field(info.num_lines, cli.lines),
                        format_field(info.num_words, cli.word),
                        format_field(info.num_bytes, cli.bytes),
                        format_field(info.num_chars, cli.chars),
                        if name == "-" {
                            "".to_string()
                        } else {
                            format!(" {name}")
                        },
                    );

                    total_lines += info.num_lines;
                    total_words += info.num_words;
                    total_bytes += info.num_bytes;
                    total_chars += info.num_chars;
                }
            }
            Err(err) => eprintln!("Failed to open {}: {}", name, err),
        }
    }

    if cli.files.len() > 1 {
        println!(
            "{}{}{}{} total",
            format_field(total_lines, cli.lines),
            format_field(total_words, cli.word),
            format_field(total_bytes, cli.bytes),
            format_field(total_chars, cli.chars)
        );
    }

    Ok(())
}

fn format_field(value: usize, show: bool) -> String {
    if show {
        format!("{value:>8}")
    } else {
        "".to_string()
    }
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let reslult = run(cli);

    Ok(())
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{count, FileInfo};
    use std::io::Cursor;

    #[test]
    fn test_count() {
        let text = "I don't want the world.\nI just want your half.\r\n";
        let info = count(Cursor::new(text));
        assert!(info.is_ok());
        let expected = FileInfo {
            num_lines: 2,
            num_words: 10,
            num_chars: 48,
            num_bytes: 48,
        };
        assert_eq!(info.unwrap(), expected);
    }

    // #[test]
    // fn test_format_field() {
    // assert_eq!(format_field(1, false), "");
    // assert_eq!(format_field(3, true), "       3");
    // assert_eq!(format_field(10, true), "      10");
    // }
}
