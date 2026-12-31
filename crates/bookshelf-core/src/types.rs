use std::{error::Error, fmt};

use crate::{ParseError, StateError};

/// A ledger could not be parsed or applied to build a bookshelf.
#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError {
    /// Invalid ledger syntax, with the physical line number.
    Syntax(ParseError),
    /// Invalid reading history, with the entry index where applicable.
    History(StateError),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(error) => error.fmt(formatter),
            Self::History(error) => error.fmt(formatter),
        }
    }
}

impl Error for LedgerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Syntax(error) => Some(error),
            Self::History(error) => Some(error),
        }
    }
}
