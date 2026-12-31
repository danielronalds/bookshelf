//! Builds the current bookshelf by applying parsed ledger events in file order.

mod types;

pub use types::{Book, Bookshelf, StateError, Status};

use std::collections::{HashMap, HashSet};

use crate::parsing::{Entry, Event};

/// Applies entries in ledger order and returns books sorted by title.
///
/// Titles are matched using Unicode lowercase while retaining the spelling
/// from each book's Add event. Removing an unread book allows it to be added
/// again as a new book.
///
/// # Errors
///
/// Returns the first invalid transition with its 1-based entry index and title.
///
/// # Examples
///
/// ```
/// use chrono::NaiveDate;
/// use bookshelf_core::parsing::{Entry, Event};
/// use bookshelf_core::state::{build_bookshelf, Status};
///
/// let added_on = NaiveDate::from_ymd_opt(2026, 9, 23).unwrap();
/// let read_on = NaiveDate::from_ymd_opt(2026, 9, 24).unwrap();
/// let entries = vec![
///     Entry {
///         date: added_on,
///         notes: None,
///         event: Event::Add {
///             title: "Good Omens".into(),
///             authors: vec!["Terry Pratchett".into(), "Neil Gaiman".into()],
///             category: "Fiction:Fantasy".into(),
///         },
///     },
///     Entry {
///         date: read_on,
///         notes: None,
///         event: Event::Read { title: "good omens".into() },
///     },
/// ];
///
/// let bookshelf = build_bookshelf(&entries).unwrap();
///
/// assert_eq!(bookshelf.books[0].title, "Good Omens");
/// assert_eq!(bookshelf.books[0].status, Status::Read {
///     date: read_on,
///     notes: None,
/// });
/// ```
pub fn build_bookshelf(entries: &[Entry]) -> Result<Bookshelf, StateError> {
    let mut books_by_title: HashMap<String, Book> = HashMap::new();

    for (index, entry) in entries.iter().enumerate() {
        let title = match &entry.event {
            Event::Add { title, .. }
            | Event::Start { title }
            | Event::Read { title }
            | Event::Remove { title }
            | Event::Dnf { title } => title,
        };
        let key = title.to_lowercase();
        let error = |reason: &str| StateError {
            entry_index: index + 1,
            title: title.clone(),
            reason: reason.into(),
        };

        match &entry.event {
            Event::Add {
                authors, category, ..
            } => {
                if books_by_title.contains_key(&key) {
                    return Err(error("book already exists"));
                }

                books_by_title.insert(
                    key,
                    Book {
                        title: title.clone(),
                        authors: authors.clone(),
                        category: category.clone(),
                        notes: entry.notes.clone(),
                        status: Status::Unread {
                            date: entry.date,
                            notes: entry.notes.clone(),
                        },
                        status_history: Vec::new(),
                    },
                );
            }
            Event::Remove { .. } => {
                let book = books_by_title
                    .get(&key)
                    .ok_or_else(|| error("book not found"))?;
                if !matches!(book.status, Status::Unread { .. }) {
                    return Err(error("only unread books can be removed"));
                }

                books_by_title.remove(&key);
            }
            Event::Start { .. } => {
                let book = books_by_title
                    .get_mut(&key)
                    .ok_or_else(|| error("book not found"))?;
                if matches!(book.status, Status::Started { .. }) {
                    return Err(error("book is already started"));
                }

                if let Some(notes) = entry.notes.clone() {
                    book.notes = Some(notes);
                }

                let next_status = Status::Started {
                    date: entry.date,
                    notes: entry.notes.clone(),
                };
                book.status_history
                    .push(std::mem::replace(&mut book.status, next_status));
            }
            Event::Read { .. } => {
                let book = books_by_title
                    .get_mut(&key)
                    .ok_or_else(|| error("book not found"))?;

                if let Some(notes) = entry.notes.clone() {
                    book.notes = Some(notes);
                }

                let next_status = Status::Read {
                    date: entry.date,
                    notes: entry.notes.clone(),
                };
                book.status_history
                    .push(std::mem::replace(&mut book.status, next_status));
            }
            Event::Dnf { .. } => {
                let book = books_by_title
                    .get_mut(&key)
                    .ok_or_else(|| error("book not found"))?;
                if !matches!(book.status, Status::Started { .. }) {
                    return Err(error("book must be started to DNF"));
                }

                if let Some(notes) = entry.notes.clone() {
                    book.notes = Some(notes);
                }

                let next_status = Status::Dnf {
                    date: entry.date,
                    notes: entry.notes.clone(),
                };
                book.status_history
                    .push(std::mem::replace(&mut book.status, next_status));
            }
        }
    }

    let mut books: Vec<_> = books_by_title.into_iter().collect();
    books.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));

    let authors: HashSet<String> = books
        .iter()
        .flat_map(|(_, book)| book.authors.iter().cloned())
        .collect();

    let categories: HashSet<String> = books
        .iter()
        .map(|(_, book)| book.category.clone())
        .collect();

    let last_updated = entries
        .iter()
        .map(|entry| entry.date)
        .max()
        .ok_or_else(|| StateError {
            entry_index: 0,
            title: "ledger".into(),
            reason: "ledger has no entries".into(),
        })?;

    Ok(Bookshelf {
        books: books.into_iter().map(|(_, book)| book).collect(),
        authors,
        last_updated,
        categories,
    })
}
