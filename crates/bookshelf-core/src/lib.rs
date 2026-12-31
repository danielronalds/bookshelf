//! A plain-text reading ledger and its current bookshelf state.
//!
//! Parse dated events from ledger text, then apply them in order to build a
//! [`state::Bookshelf`].
//!
//! # Examples
//!
//! ```
//! use bookshelf_core::parsing::parse;
//! use bookshelf_core::state::{build_bookshelf, Status};
//!
//! let ledger_text = r#"
//! 2026-09-23 Add "Good Omens" by "Terry Pratchett", "Neil Gaiman" to Fiction:Fantasy
//!
//! 2026-09-24 Read "good omens"
//! "#;
//! let entries = parse(ledger_text).unwrap();
//!
//! let bookshelf = build_bookshelf(&entries).unwrap();
//!
//! assert_eq!(bookshelf.books[0].title, "Good Omens");
//! assert_eq!(bookshelf.books[0].status, Status::Read {
//!     date: chrono::NaiveDate::from_ymd_opt(2026, 9, 24).unwrap(),
//!     notes: None,
//! });
//! ```

pub mod filter;
pub mod parsing;
pub mod state;
