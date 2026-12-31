//! Filter current books without changing their order.

mod types;

pub use types::{BookFilter, StatusFilter};

use crate::state::Book;

pub fn filter_books<'books>(
    books: &'books [Book],
    filter: &BookFilter,
) -> impl Iterator<Item = &'books Book> {
    books.iter().filter(move |book| {
        if !filter.statuses.is_empty()
            && !filter.statuses.contains(&StatusFilter::from(&book.status))
        {
            return false;
        }

        if let Some(category) = &filter.category
            && !book.category.to_lowercase().contains(category)
        {
            return false;
        }

        if !filter.authors.is_empty()
            && !book.authors.iter().any(|author| {
                let author = author.to_lowercase();
                filter.authors.iter().any(|query| author.contains(query))
            })
        {
            return false;
        }

        if let Some(title) = &filter.title
            && !book.title.to_lowercase().contains(title)
        {
            return false;
        }

        let status_date = *book.status.date();
        filter.status_from.is_none_or(|from| status_date >= from)
            && filter.status_until.is_none_or(|until| status_date <= until)
    })
}
