mod types;

pub use types::StatusFilter;

use crate::state::Book;

/// TODO: Fill this out
pub fn filter_books<'a>(
    books: &'a [Book],
    statuses: &[StatusFilter],
    category: Option<String>,
    authors: Vec<String>,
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

            is_match
        })
        .collect()
}
