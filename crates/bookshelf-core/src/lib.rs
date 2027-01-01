//! Load and query a plain-text reading ledger.
//!
//! [`Bookshelf::from_ledger`] validates the source and builds the current shelf.
//! Use [`Bookshelf::books`] to browse it or [`Bookshelf::matching`] to query it.
//!
//! # Examples
//!
//! ```
//! use bookshelf_core::{ShelfQuery, Bookshelf, StatusFilter};
//!
//! let ledger = r#"
//! 2026-09-23 Add "Good Omens" by "Terry Pratchett", "Neil Gaiman" to Fiction:Fantasy
//! 2026-09-24 Read "good omens"
//! "#;
//! let shelf = Bookshelf::from_ledger(ledger)?;
//! let query = ShelfQuery::builder()
//!     .statuses([StatusFilter::Read])
//!     .category("fantasy")
//!     .build()?;
//!
//! let first_match = shelf.matching(&query).next().unwrap();
//! assert_eq!(first_match.title, "Good Omens");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod filter;
mod parsing;
mod state;
mod types;

pub use filter::{ShelfQuery, ShelfQueryBuilder, StatusFilter};
pub use parsing::ParseError;
pub use state::{Book, Bookshelf, StateError, Status};
pub use types::LedgerError;

impl Bookshelf {
    /// Builds an owned snapshot by parsing the ledger and applying its entries in file order.
    ///
    /// # Errors
    ///
    /// Returns [`LedgerError::Syntax`] for invalid text or [`LedgerError::History`]
    /// for an invalid transition or a ledger with no entries. Syntax is checked
    /// for the entire ledger before checking its history.
    ///
    /// # Examples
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
    pub fn from_ledger(text: &str) -> Result<Self, LedgerError> {
        let entries = parsing::parse(text).map_err(LedgerError::Syntax)?;

        state::build_bookshelf(&entries).map_err(LedgerError::History)
    }

    /// Lazily yields references to matching books in shelf order.
    ///
    /// The iterator borrows the shelf and query while it is in use. Yielded
    /// book references borrow the shelf. Use [`Iterator::next`] to stop at the
    /// first match, or [`Iterator::collect`] to keep the matches.
    ///
    /// # Examples
    ///
    /// ```
    /// use bookshelf_core::{ShelfQuery, Bookshelf, StatusFilter};
    ///
    /// let shelf = Bookshelf::from_ledger(
    ///     r#"2026-01-01 Add "A Book" by "An Author""#,
    /// )?;
    /// let unread = ShelfQuery::builder().statuses([StatusFilter::Unread]).build()?;
    /// let first = shelf.matching(&unread).next().unwrap();
    /// assert_eq!(first.title, "A Book");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn matching<'shelf>(
        &'shelf self,
        query: &ShelfQuery,
    ) -> impl Iterator<Item = &'shelf Book> {
        filter::filter_books(self.books(), query)
    }
}
