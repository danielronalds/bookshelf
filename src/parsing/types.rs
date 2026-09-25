use chrono::NaiveDate;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub date: NaiveDate,
    pub description: Option<String>,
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

#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}
