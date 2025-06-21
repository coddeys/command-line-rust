use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    text: Vec<String>,

    /// Do not print newline
    #[arg(short, long)]
    newline_omit: bool,
}

fn main() {
    let cli = Cli::parse();
    let text = cli.text;
    let newline_omit = cli.newline_omit;

    let ending = if newline_omit { "" } else { "\n" };

    println!("{}{}", text.join(""), ending)
}
