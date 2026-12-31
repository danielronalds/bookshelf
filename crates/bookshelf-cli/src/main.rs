mod cli;

use clap::Parser;
use cli::{Cli, Command, commands};

fn main() {
    let cli = Cli::parse();
    let command = cli.command.unwrap_or(Command::List(Default::default()));
    let result = match command {
        Command::Check => commands::check(cli.file),
        Command::Authors => commands::authors(cli.file),
        Command::Categories => commands::categories(cli.file),
        Command::List(args) => commands::list(cli.file, args),
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
