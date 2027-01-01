use std::{env, error::Error, fs, io, path::PathBuf};

use bookshelf_core::{BookFilter, Bookshelf};
use tabled::{
    Table,
    settings::{Style, Width, location::ByColumnName},
};

use super::types::{BookRow, ListArgs};

pub fn check(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    load_bookshelf(file)?;

    Ok(())
}

pub fn authors(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = load_bookshelf(file)?;

    for author in bookshelf.authors() {
        println!("{author}");
    }

    Ok(())
}

pub fn categories(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = load_bookshelf(file)?;

    for category in bookshelf.categories() {
        println!("{category}");
    }

    Ok(())
}

pub fn list(file: Option<PathBuf>, args: ListArgs) -> Result<(), Box<dyn Error>> {
    let bookshelf = load_bookshelf(file)?;

    let mut filter = BookFilter::new()
        .statuses(args.status.into_iter().map(Into::into))
        .authors(args.authors);
    if let Some(category) = args.category {
        filter = filter.category(category);
    }
    if let Some(title) = args.book_title {
        filter = filter.title(title);
    }
    if let Some(from) = args.from {
        filter = filter.status_from(from);
    }
    if let Some(until) = args.until {
        filter = filter.status_until(until);
    }

    let num_of_books = bookshelf.books().len();
    let filtered_books: Vec<_> = bookshelf.matching(&filter).collect();
    let num_of_filtered_books = filtered_books.len();

    let mut table = Table::new(filtered_books.into_iter().map(BookRow::from));
    table
        .with(Style::modern())
        .modify(ByColumnName::new("Title"), Width::wrap(30).keep_words(true))
        .modify(
            ByColumnName::new("Author/s"),
            Width::wrap(20).keep_words(true),
        )
        .modify(ByColumnName::new("Notes"), Width::wrap(40).keep_words(true));

    println!("Bookshelf {}", bookshelf.last_updated());

    println!("{table}");

    println!("{num_of_filtered_books} of {num_of_books} books listed");

    Ok(())
}

/// Reads the ledger and includes its path in file errors.
fn load_bookshelf(file: Option<PathBuf>) -> Result<Bookshelf, Box<dyn Error>> {
    // Clap's env binding rejects an empty BOOKSHELF_FILE before default help can run.
    let file = file
        .or_else(|| {
            env::var_os("BOOKSHELF_FILE")
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "a file is required: pass --file or set BOOKSHELF_FILE",
            )
        })?;
    let text = fs::read_to_string(&file)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", file.display())))?;

    Bookshelf::from_ledger(&text).map_err(Into::into)
}
