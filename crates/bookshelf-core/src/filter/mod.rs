//! Filter books by current reading status, category and author.
//!
//! Combine filters to narrow a bookshelf without changing its book order.

mod types;

use chrono::NaiveDate;
pub use types::StatusFilter;

use crate::state::Book;

/// Returns books matching all supplied filters, preserving their input order.
///
/// An empty status or author list matches any status or author, and `None`
/// matches any category. Statuses match exactly; category and author filters
/// match case-insensitive substrings. A book matches the author filter when
/// any of its authors matches any supplied name.
///
/// # Examples
///
/// ```
/// use bookshelf_core::filter::{filter_books, StatusFilter};
/// use bookshelf_core::parsing::parse;
/// use bookshelf_core::state::build_bookshelf;
///
/// let entries = parse(r#"
/// 2026-09-23 Add "Good Omens" by "Terry Pratchett", "Neil Gaiman" to Fiction:Fantasy
///
/// 2026-09-24 Read "Good Omens"
///
/// 2026-09-25 Add "Other Book" by "Another Author" to Fiction:Fantasy
/// "#).unwrap();
/// let bookshelf = build_bookshelf(&entries).unwrap();
///
/// let books = filter_books(
///     &bookshelf.books,
///     &[StatusFilter::Read],
///     Some("fantasy".into()),
///     vec!["gaiman".into()],
///     None,
///     None,
///     None,
/// );
///
/// assert_eq!(books.len(), 1);
/// ```
pub fn filter_books<'a>(
    books: &'a [Book],
    statuses: &[StatusFilter],
    category: Option<String>,
    authors: Vec<String>,
    book_title: Option<String>,
    from: Option<NaiveDate>,
    until: Option<NaiveDate>,
) -> Vec<&'a Book> {
    books
        .iter()
        .filter(|book| {
            let mut is_match = true;

            if !statuses.is_empty() {
                is_match &= statuses.contains(&StatusFilter::from(&book.status))
            }

            if let Some(category) = &category {
                is_match &= book
                    .category
                    .to_lowercase()
                    .contains(&category.to_lowercase())
            }

            if !authors.is_empty() {
                is_match &= authors.iter().any(|author| {
                    book.authors.iter().any(|book_author| {
                        book_author.to_lowercase().contains(&author.to_lowercase())
                    })
                })
            }

            if let Some(book_title) = &book_title {
                is_match &= book
                    .title
                    .to_lowercase()
                    .contains(&book_title.to_lowercase())
            }

            if let Some(from) = from {
                is_match &= &from <= book.status.date()
            }

            if let Some(until) = until {
                is_match &= &until >= book.status.date()
            }

            is_match
        })
        .collect()
}
