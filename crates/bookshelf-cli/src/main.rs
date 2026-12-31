mod cli;

use clap::Parser;
use cli::{Cli, Command, commands};

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Check) => commands::check(cli.file),
        Some(Command::Authors) => commands::authors(cli.file),
        Some(Command::Categories) => commands::categories(cli.file),
        Some(Command::List {
            status,
            category,
            authors,
            book_title,
            from,
            until,
        }) => {
            let statuses = status.into_iter().map(Into::into).collect::<Vec<_>>();
            commands::list(
                cli.file, &statuses, category, authors, book_title, from, until,
            )
        }
        None => commands::list(cli.file, &[], None, vec![], None, None, None),
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
