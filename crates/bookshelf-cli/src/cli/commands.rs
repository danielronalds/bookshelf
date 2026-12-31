use std::{error::Error, fs, io, path::PathBuf};

use bookshelf_core::{
    filter::{StatusFilter, filter_books},
    parsing, state,
};
use chrono::NaiveDate;
use tabled::{
    Table,
    settings::{Style, Width, location::ByColumnName},
};

use super::types::BookRow;

pub fn check(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let _ = build_bookshelf(file)?;

    Ok(())
}

pub fn authors(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = build_bookshelf(file)?;

    let mut authors: Vec<&String> = bookshelf.authors.iter().collect();
    authors.sort();

    for author in authors {
        println!("{author}");
    }

    Ok(())
}

pub fn categories(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = build_bookshelf(file)?;

    let mut categories: Vec<&String> = bookshelf.categories.iter().collect();
    categories.sort();

    for category in categories {
        println!("{category}");
    }

    Ok(())
}

pub fn list(
    file: Option<PathBuf>,
    statuses: &[StatusFilter],
    category: Option<String>,
    authors: Vec<String>,
    book_title: Option<String>,
    from: Option<NaiveDate>,
    until: Option<NaiveDate>,
) -> Result<(), Box<dyn Error>> {
    let bookshelf = build_bookshelf(file)?;
    let num_of_books = bookshelf.books.len();

    let filtered_books = filter_books(
        &bookshelf.books,
        statuses,
        category,
        authors,
        book_title,
        from,
        until,
    );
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

    println!("Bookshelf {}", bookshelf.last_updated);

    println!("{table}");

    println!("{num_of_filtered_books} of {num_of_books} books listed");

    Ok(())
}

/// Helper function to streamline building the state of the program
fn build_bookshelf(file: Option<PathBuf>) -> Result<state::Bookshelf, Box<dyn Error>> {
    let file = file.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "a file is required: pass --file or set BOOKSHELF_FILE",
        )
    })?;
    let text = fs::read_to_string(&file)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", file.display())))?;
    let entries = parsing::parse(&text)?;

    let bookshelf = state::build_bookshelf(&entries)?;

    Ok(bookshelf)
}
