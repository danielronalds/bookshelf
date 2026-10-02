mod cli;

use clap::Parser;
use cli::{Cli, Command, commands};

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Check => commands::check(cli.file),
        Command::Authors => commands::authors(cli.file),
        Command::Categories => commands::categories(cli.file),
        Command::List {
            status,
            category,
            authors,
        } => commands::list(cli.file, &status, category, authors),
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
