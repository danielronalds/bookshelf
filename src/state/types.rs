use chrono::NaiveDate;
use std::{collections::HashSet, fmt};

/// The current books, sorted by title when built from a ledger.
#[derive(Debug, PartialEq, Eq)]
pub struct Bookshelf {
    pub books: Vec<Book>,
    pub authors: HashSet<String>,
}

/// A book's details from its Add event and its current and previous statuses.
#[derive(Debug, PartialEq, Eq)]
pub struct Book {
    pub title: String,
    pub authors: Vec<String>,
    pub category: String,
    pub description: Option<String>,
    pub status: Status,
    /// Prior statuses in ledger order, excluding the current status.
    pub status_history: Vec<Status>,
}

/// The event that established a book's current or former reading status.
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Unread {
        date: NaiveDate,
    },
    Started {
        date: NaiveDate,
        description: Option<String>,
    },
    Read {
        date: NaiveDate,
        description: Option<String>,
    },
    Dnf {
        date: NaiveDate,
        description: Option<String>,
    },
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
