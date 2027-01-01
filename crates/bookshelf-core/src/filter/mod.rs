//! Filter current books without changing their order.

mod types;

pub use types::{ShelfQuery, ShelfQueryBuilder, StatusFilter};

use crate::state::Book;

pub fn filter_books<'books>(
    books: &'books [Book],
    query: &ShelfQuery,
) -> impl Iterator<Item = &'books Book> {
    books.iter().filter(move |book| {
        if !query.statuses.is_empty() && !query.statuses.contains(&StatusFilter::from(&book.status))
        {
            return false;
        }

        if let Some(category) = &query.category
            && !book.category.to_lowercase().contains(category)
        {
            return false;
        }

        if !query.authors.is_empty()
            && !book.authors.iter().any(|author| {
                let author = author.to_lowercase();
                query
                    .authors
                    .iter()
                    .any(|substring| author.contains(substring))
            })
        {
            return false;
        }

        if let Some(title) = &query.title
            && !book.title.to_lowercase().contains(title)
        {
            return false;
        }

        let status_date = *book.status.date();
        query.status_from.is_none_or(|from| status_date >= from)
            && query.status_until.is_none_or(|until| status_date <= until)
    })
}
