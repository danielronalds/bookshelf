use std::path::PathBuf;

use bookshelf::filter::StatusFilter;
use chrono::NaiveDate;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "A plain-text reading ledger")]
pub struct Cli {
    /// Path to the bookshelf ledger (overrides BOOKSHELF_FILE).
    #[arg(short, long, env = "BOOKSHELF_FILE", global = true)]
    pub file: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Validate the ledger's syntax and book history.
    Check,
    /// List all authors of books in the bookshelf
    Authors,
    /// List all categories in the bookshelf
    Categories,
    /// Display all books currently on the shelf.
    List {
        /// Filter by one or more comma-separated current statuses.
        #[arg(short, long, value_delimiter = ',')]
        status: Vec<StatusFilter>,
        /// Filter by a case-insensitive category substring.
        #[arg(short, long)]
        category: Option<String>,
        /// Filter by one or more comma-separated authors. Case-Insensitive.
        #[arg(short, long, value_delimiter = ',')]
        authors: Vec<String>,
        /// Filter by book title. Case-Insensitive.
        #[arg(value_name = "BOOK_TITLE")]
        book_title: Option<String>,
        /// Include books whose current status dates from this date onwards (inclusive).
        #[arg(long)]
        from: Option<NaiveDate>,
        /// Include books whose current status dates up to this date (inclusive).
        #[arg(long)]
        until: Option<NaiveDate>,
    },
}
