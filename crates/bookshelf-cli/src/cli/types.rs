use std::path::PathBuf;

use bookshelf_core::{Book, Status, StatusFilter};
use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand, ValueEnum};
use tabled::Tabled;

#[derive(Parser)]
#[command(bin_name = env!("CARGO_BIN_NAME"), about = "A plain-text reading ledger")]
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
    List(ListArgs),
}

#[derive(Args)]
pub struct ListArgs {
    /// Filter by one or more comma-separated current statuses.
    #[arg(short, long, value_delimiter = ',')]
    pub status: Vec<StatusArgument>,
    /// Filter by a case-insensitive category substring.
    #[arg(short, long)]
    pub category: Option<String>,
    /// Filter by one or more comma-separated authors. Case-Insensitive.
    #[arg(short, long, value_delimiter = ',')]
    pub authors: Vec<String>,
    /// Filter by book title. Case-Insensitive.
    #[arg(value_name = "BOOK_TITLE")]
    pub book_title: Option<String>,
    /// Include books whose current status dates from this date onwards (inclusive).
    #[arg(long)]
    pub from: Option<NaiveDate>,
    /// Include books whose current status dates up to this date (inclusive).
    #[arg(long)]
    pub until: Option<NaiveDate>,
}

#[derive(Clone, ValueEnum)]
pub enum StatusArgument {
    Read,
    Unread,
    Started,
    Dnf,
}

impl From<StatusArgument> for StatusFilter {
    fn from(status: StatusArgument) -> Self {
        match status {
            StatusArgument::Read => Self::Read,
            StatusArgument::Unread => Self::Unread,
            StatusArgument::Started => Self::Started,
            StatusArgument::Dnf => Self::Dnf,
        }
    }
}

#[derive(Tabled)]
#[tabled(rename_all = "PascalCase")]
pub(super) struct BookRow<'a> {
    title: &'a str,
    #[tabled(rename = "Author/s")]
    authors: String,
    category: &'a str,
    notes: &'a str,
    status: &'a Status,
}

impl<'a> From<&'a Book> for BookRow<'a> {
    fn from(book: &'a Book) -> Self {
        Self {
            title: &book.title,
            authors: book.authors.join(", "),
            category: &book.category,
            notes: book.notes.as_deref().unwrap_or(""),
            status: &book.status,
        }
    }
}
