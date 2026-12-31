use chrono::NaiveDate;

use crate::state::Status;

/// Reusable criteria for querying the current shelf.
///
/// A new filter matches every book. Criteria for different fields must all
/// match. Within the author and status fields, any supplied value can match.
/// Text criteria use case-insensitive substrings. Date bounds are inclusive
/// and refer to the book's current status.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BookFilter {
    pub(super) statuses: Vec<StatusFilter>,
    pub(super) authors: Vec<String>,
    pub(super) category: Option<String>,
    pub(super) title: Option<String>,
    pub(super) status_from: Option<NaiveDate>,
    pub(super) status_until: Option<NaiveDate>,
}

impl BookFilter {
    /// Creates a filter with no restrictions.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    ///
    /// assert_eq!(BookFilter::new(), BookFilter::default());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the allowed current statuses, replacing the previous selection.
    ///
    /// An empty selection allows every status.
    ///
    /// ```
    /// use bookshelf_core::{BookFilter, StatusFilter};
    ///
    /// let filter = BookFilter::new()
    ///     .statuses([StatusFilter::Read, StatusFilter::Started]);
    /// ```
    pub fn statuses(mut self, statuses: impl IntoIterator<Item = StatusFilter>) -> Self {
        self.statuses = statuses.into_iter().collect();
        self
    }

    /// Sets the author substrings, replacing the previous selection.
    ///
    /// Any author may match any supplied substring. An empty selection
    /// allows every author.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    ///
    /// let filter = BookFilter::new().authors(["Pratchett", "Gaiman"]);
    /// ```
    pub fn authors(mut self, authors: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.authors = authors
            .into_iter()
            .map(|author| author.as_ref().to_lowercase())
            .collect();
        self
    }

    /// Sets the category substring, replacing the previous category criterion.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    ///
    /// let filter = BookFilter::new().category("fantasy");
    /// ```
    pub fn category(mut self, category: impl AsRef<str>) -> Self {
        self.category = Some(category.as_ref().to_lowercase());
        self
    }

    /// Sets the title substring, replacing the previous title criterion.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    ///
    /// let filter = BookFilter::new().title("good omens");
    /// ```
    pub fn title(mut self, title: impl AsRef<str>) -> Self {
        self.title = Some(title.as_ref().to_lowercase());
        self
    }

    /// Sets the earliest allowed date for the current status, inclusive.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    /// use chrono::NaiveDate;
    ///
    /// let january = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    /// let filter = BookFilter::new().status_from(january);
    /// ```
    pub fn status_from(mut self, date: NaiveDate) -> Self {
        self.status_from = Some(date);
        self
    }

    /// Sets the latest allowed date for the current status, inclusive.
    ///
    /// ```
    /// use bookshelf_core::BookFilter;
    /// use chrono::NaiveDate;
    ///
    /// let january_end = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
    /// let filter = BookFilter::new().status_until(january_end);
    /// ```
    pub fn status_until(mut self, date: NaiveDate) -> Self {
        self.status_until = Some(date);
        self
    }
}

/// A reading status without its event date or notes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StatusFilter {
    Read,
    Unread,
    Started,
    Dnf,
}

impl From<&Status> for StatusFilter {
    fn from(status: &Status) -> Self {
        match status {
            Status::Read { .. } => Self::Read,
            Status::Unread { .. } => Self::Unread,
            Status::Started { .. } => Self::Started,
            Status::Dnf { .. } => Self::Dnf,
        }
    }
}
