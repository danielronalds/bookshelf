use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "A plain-text reading ledger")]
pub struct Cli {
    /// Path to the shelf ledger (overrides SHELF_FILE).
    #[arg(short, long, env = "SHELF_FILE", global = true)]
    pub file: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Validate the ledger's syntax and book history.
    Check,
    /// List all authors of books in the bookshelf
    Authors,
    /// Display all books currently on the shelf.
    List,
}
