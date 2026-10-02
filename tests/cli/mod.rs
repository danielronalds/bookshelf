mod check;
mod collections;
mod list;

use std::process::{Command, Output};

fn shelf(args: &[&str], file_from_environment: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shelf"));
    command.args(args).env_remove("SHELF_FILE");
    if let Some(file) = file_from_environment {
        command.env("SHELF_FILE", file);
    }
    command.output().unwrap()
}
