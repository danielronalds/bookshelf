use std::{error::Error, fs, io, path::PathBuf};

use shelf::{parsing, state};
use tabled::{Table, settings::Style};

pub fn check(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let _ = build_bookshelf(file)?;

    Ok(())
}

pub fn authors(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = build_bookshelf(file)?;

    for author in bookshelf.authors {
        println!("{author}");
    }

    Ok(())
}

pub fn list(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let bookshelf = build_bookshelf(file)?;

    let mut table = Table::new(bookshelf.books);
    table.with(Style::modern());

    println!("Bookshelf {}", bookshelf.last_updated);

    println!("{table}");

    Ok(())
}

/// Helper function to streamline building the state of the program
fn build_bookshelf(file: Option<PathBuf>) -> Result<state::Bookshelf, Box<dyn Error>> {
    let file = file.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "a file is required: pass --file or set SHELF_FILE",
        )
    })?;
    let text = fs::read_to_string(&file)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", file.display())))?;
    let entries = parsing::parse(&text)?;

    let bookshelf = state::build_bookshelf(&entries)?;

    Ok(bookshelf)
}
