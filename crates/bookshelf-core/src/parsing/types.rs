use chrono::NaiveDate;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub date: NaiveDate,
    pub notes: Option<String>,
    pub event: Event,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Add {
        title: String,
        authors: Vec<String>,
        category: String,
    },
    Start {
        title: String,
    },
    Read {
        title: String,
    },
    Remove {
        title: String,
    },
    Dnf {
        title: String,
    },
}

/// A ledger syntax error.
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    /// The physical line number, starting at 1.
    pub line: usize,
    /// A description of the invalid syntax.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}
