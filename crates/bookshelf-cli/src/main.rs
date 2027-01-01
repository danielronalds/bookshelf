mod cli;

use clap::{CommandFactory, Parser};
use cli::{Cli, Command, commands};

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Command::Check) => commands::check(cli.file),
        Some(Command::Authors) => commands::authors(cli.file),
        Some(Command::Categories) => commands::categories(cli.file),
        Some(Command::List(args)) => commands::list(cli.file, args),
        None => Cli::command().print_help().map_err(Into::into),
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
