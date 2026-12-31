mod check;
mod collections;
mod help;
mod list;

use std::process::{Command, Output};

fn bookshelf(args: &[&str], file_from_environment: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bookshelf"));
    command
        .args(args)
        .env_remove("BOOKSHELF_FILE")
        .env_remove("SHELF_FILE");
    if let Some(file) = file_from_environment {
        command.env("BOOKSHELF_FILE", file);
    }
    command.output().unwrap()
}
