use chrono::NaiveDate;
use std::{collections::HashSet, fmt, fmt::Display};

/// An owned snapshot of the current bookshelf.
#[derive(Debug, PartialEq, Eq)]
pub struct Bookshelf {
    pub(super) books: Vec<Book>,
    pub(super) authors: HashSet<String>,
    pub(super) categories: HashSet<String>,
    pub(super) last_updated: NaiveDate,
}

impl Bookshelf {
    /// Borrows all current books, sorted by their Unicode-lowercased titles.
    ///
    /// ```
    /// use bookshelf_core::Bookshelf;
    ///
    /// let shelf = Bookshelf::from_ledger(
    ///     r#"2026-01-01 Add "A Book" by "An Author""#,
    /// )?;
    /// assert_eq!(shelf.books()[0].title, "A Book");
    /// # Ok::<(), bookshelf_core::LedgerError>(())
    /// ```
    pub fn books(&self) -> &[Book] {
        &self.books
    }

    /// Returns the distinct authors of current books, sorted by name.
    ///
    /// ```
    /// use bookshelf_core::Bookshelf;
    ///
    /// let shelf = Bookshelf::from_ledger(
    ///     r#"2026-01-01 Add "A Book" by "Z. Author", "A. Author""#,
    /// )?;
    /// assert_eq!(shelf.authors(), ["A. Author", "Z. Author"]);
    /// # Ok::<(), bookshelf_core::LedgerError>(())
    /// ```
    pub fn authors(&self) -> Vec<&str> {
        let mut authors: Vec<_> = self.authors.iter().map(String::as_str).collect();
        authors.sort_unstable();
        authors
    }

    /// Returns the distinct categories of current books, sorted by name.
    ///
    /// ```
    /// use bookshelf_core::Bookshelf;
    ///
    /// let shelf = Bookshelf::from_ledger(
    ///     r#"2026-01-01 Add "A Book" by "An Author" to Fiction:Fantasy"#,
    /// )?;
    /// assert_eq!(shelf.categories(), ["Fiction:Fantasy"]);
    /// # Ok::<(), bookshelf_core::LedgerError>(())
    /// ```
    pub fn categories(&self) -> Vec<&str> {
        let mut categories: Vec<_> = self.categories.iter().map(String::as_str).collect();
        categories.sort_unstable();
        categories
    }

    /// Returns the greatest date across all ledger entries.
    ///
    /// ```
    /// use bookshelf_core::Bookshelf;
    /// use chrono::NaiveDate;
    ///
    /// let shelf = Bookshelf::from_ledger(
    ///     r#"2026-01-02 Add "A Book" by "An Author"
    /// 2026-01-01 Read "A Book""#,
    /// )?;
    /// assert_eq!(shelf.last_updated(), NaiveDate::from_ymd_opt(2026, 1, 2).unwrap());
    /// # Ok::<(), bookshelf_core::LedgerError>(())
    /// ```
    pub fn last_updated(&self) -> NaiveDate {
        self.last_updated
    }
}

/// A book's details from its Add event and its current and previous statuses.
#[derive(Debug, PartialEq, Eq)]
pub struct Book {
    pub title: String,
    pub authors: Vec<String>,
    pub category: String,
    pub notes: Option<String>,
    pub status: Status,
    /// Prior statuses in ledger order, excluding the current status.
    pub status_history: Vec<Status>,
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
    /// Borrows the date of the event that established this status.
    ///
    /// ```
    /// use bookshelf_core::Status;
    /// use chrono::NaiveDate;
    ///
    /// let date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    /// let status = Status::Read { date, notes: None };
    /// assert_eq!(status.date(), &date);
    /// ```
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

/// A ledger history error.
#[derive(Debug, PartialEq, Eq)]
pub struct StateError {
    /// The 1-based index of the invalid entry, or 0 when the ledger has no entries.
    pub entry_index: usize,
    /// The book title associated with the error, or `ledger` for an empty ledger.
    pub title: String,
    /// A description of the invalid transition or empty ledger.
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
