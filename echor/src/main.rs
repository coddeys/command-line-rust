use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "Echo")]
#[command(version = "0.1.0")]
#[command(about = "Does awesome things", long_about = None)]
struct Cli {
    /// Do not print newline
    #[arg(short, long)]
    newline_omit: bool,

    /// Input text
    text: Option<Vec<String>>,
}

fn main() {
    let cli = Cli::parse();
    let text = cli.text.unwrap();
    let newline_omit = cli.newline_omit;

    let ending = if newline_omit { "" } else { "\n" };

    println!("{}{}", text.join(""), ending)
}
