mod types;

pub use types::StatusFilter;

use crate::state::Book;

/// TODO: Fill this out
pub fn filter_books<'a>(books: &'a [Book], statuses: &[StatusFilter]) -> Vec<&'a Book> {
    books
        .iter()
        .filter(|book| {
            let mut is_match = true;

            if !statuses.is_empty() {
                is_match &= statuses.contains(&StatusFilter::from(&book.status))
            }

            is_match
        })
        .collect()
}
