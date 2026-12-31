mod cli;

use clap::{CommandFactory, FromArgMatches};
use cli::{Cli, Command, commands};

fn main() {
    let mut parser = Cli::command();
    let mut matches = parser.get_matches_mut();
    let cli = Cli::from_arg_matches_mut(&mut matches)
        .unwrap_or_else(|error| error.format(&mut parser).exit());

    let result = match cli.command {
        Some(Command::Check) => commands::check(cli.file),
        Some(Command::Authors) => commands::authors(cli.file),
        Some(Command::Categories) => commands::categories(cli.file),
        Some(Command::List(args)) => commands::list(cli.file, args),
        None => parser.print_help().map_err(Into::into),
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
