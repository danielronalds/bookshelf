use std::{error::Error, fs, io, path::PathBuf};

use shelf::{parsing, state};

pub fn check(file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let file = file.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "a file is required: pass --file or set SHELF_FILE",
        )
    })?;
    let text = fs::read_to_string(&file)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", file.display())))?;
    let entries = parsing::parse(&text)?;

    state::build_bookshelf(&entries)?;

    Ok(())
}
