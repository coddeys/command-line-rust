use color_eyre::Result;
use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(name = "Commr")]
#[command(version = "0.0.1")]
pub struct Cli {
    /// Input file 1
    #[arg()]
    file1: String,

    /// Input file 2
    #[arg()]
    file2: String,

    /// Suppress printing of column 1
    #[arg(short('1'), action(ArgAction::SetFalse))]
    show_col1: bool,

    /// Suppress printing of column 2
    #[arg(short('2'), action(ArgAction::SetFalse))]
    show_col2: bool,

    /// Suppress printing of column 3
    #[arg(short('3'), action(ArgAction::SetFalse))]
    show_col3: bool,

    /// Output delimiter
    #[arg(short, long("output-delimiter"), default_value = "\t")]
    delimiter: String,

    /// Case-insensitive comparison of lines
    #[arg(short, long)]
    insensitive: bool,
}


fn main() -> Result<()> {
    color_eyre::install();

    let cli = Cli::parse();

    Ok(())
}
