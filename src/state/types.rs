use chrono::NaiveDate;
use std::{collections::HashSet, fmt, fmt::Display};
use tabled::Tabled;

/// The current books, sorted by title when built from a ledger.
#[derive(Debug, PartialEq, Eq)]
pub struct Bookshelf {
    pub books: Vec<Book>,
    pub authors: HashSet<String>,
    pub categories: HashSet<String>,
    pub last_updated: NaiveDate,
}

/// A book's details from its Add event and its current and previous statuses.
#[derive(Debug, PartialEq, Eq, Tabled)]
#[tabled(rename_all = "PascalCase")]
pub struct Book {
    pub title: String,
    #[tabled(display = "format_authors", rename = "Author/s")]
    pub authors: Vec<String>,
    pub category: String,
    #[tabled(display = "format_notes")]
    pub notes: Option<String>,
    pub status: Status,
    /// Prior statuses in ledger order, excluding the current status.
    #[tabled(skip)]
    pub status_history: Vec<Status>,
}

fn format_authors(authors: &[String]) -> String {
    authors.join(", ")
}

fn format_notes(notes: &Option<String>) -> &str {
    notes.as_deref().unwrap_or("")
}

/// The event that established a book's current or former reading status.
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Unread {
        date: NaiveDate,
        notes: Option<String>,
    },
    Started {
        date: NaiveDate,
        notes: Option<String>,
    },
    Read {
        date: NaiveDate,
        notes: Option<String>,
    },
    Dnf {
        date: NaiveDate,
        notes: Option<String>,
    },
}

impl Status {
    pub fn date(&self) -> &NaiveDate {
        match self {
            Self::Unread { date, .. }
            | Self::Started { date, .. }
            | Self::Read { date, .. }
            | Self::Dnf { date, .. } => date,
        }
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Unread { .. } => "Unread".to_string(),
                Self::Started { date, .. } => format!("Started {}", date),
                Self::Read { date, .. } => format!("Read {}", date),
                Self::Dnf { date, .. } => format!("Dnf {}", date),
            }
        )
    }
}

/// A failed event transition, identified by its 1-based entry index.
#[derive(Debug, PartialEq, Eq)]
pub struct StateError {
    pub entry_index: usize,
    pub title: String,
    pub reason: String,
}

impl fmt::Display for StateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "entry {} ({}): {}",
            self.entry_index, self.title, self.reason
        )
    }
}

impl std::error::Error for StateError {}
