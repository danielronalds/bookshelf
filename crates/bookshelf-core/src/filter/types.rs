use chrono::NaiveDate;

use crate::state::Status;

/// Validated criteria for querying the current shelf.
///
/// Start with [`ShelfQuery::builder`] and finish with [`ShelfQueryBuilder::build`].
/// Criteria for different fields must all match. Within the author and status
/// fields, any supplied value can match. Text criteria use case-insensitive
/// substrings. Date bounds are inclusive and refer to the book's current status.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShelfQuery {
    pub(super) statuses: Vec<StatusFilter>,
    pub(super) authors: Vec<String>,
    pub(super) category: Option<String>,
    pub(super) title: Option<String>,
    pub(super) status_from: Option<NaiveDate>,
    pub(super) status_until: Option<NaiveDate>,
}

impl ShelfQuery {
    /// Creates a query builder with no restrictions.
    ///
    /// ```
    /// use bookshelf_core::ShelfQuery;
    ///
    /// let query = ShelfQuery::builder().build().unwrap();
    /// ```
    pub fn builder() -> ShelfQueryBuilder {
        ShelfQueryBuilder::default()
    }
}

/// Configures criteria before building a [`ShelfQuery`]. Start with [`ShelfQuery::builder`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ShelfQueryBuilder {
    statuses: Vec<StatusFilter>,
    authors: Vec<String>,
    category: Option<String>,
    title: Option<String>,
    status_from: Option<NaiveDate>,
    status_until: Option<NaiveDate>,
}

impl ShelfQueryBuilder {
    /// Sets the allowed current statuses, replacing the previous selection.
    ///
    /// An empty selection allows every status.
    ///
    /// ```
    /// use bookshelf_core::{ShelfQuery, StatusFilter};
    ///
    /// let builder = ShelfQuery::builder()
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
    /// use bookshelf_core::ShelfQuery;
    ///
    /// let builder = ShelfQuery::builder().authors(["Pratchett", "Gaiman"]);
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
    /// use bookshelf_core::ShelfQuery;
    ///
    /// let builder = ShelfQuery::builder().category("fantasy");
    /// ```
    pub fn category(mut self, category: impl AsRef<str>) -> Self {
        self.category = Some(category.as_ref().to_lowercase());
        self
    }

    /// Sets the title substring, replacing the previous title criterion.
    ///
    /// ```
    /// use bookshelf_core::ShelfQuery;
    ///
    /// let builder = ShelfQuery::builder().title("good omens");
    /// ```
    pub fn title(mut self, title: impl AsRef<str>) -> Self {
        self.title = Some(title.as_ref().to_lowercase());
        self
    }

    /// Sets the earliest allowed date for the current status, inclusive.
    ///
    /// ```
    /// use bookshelf_core::ShelfQuery;
    /// use chrono::NaiveDate;
    ///
    /// let january = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    /// let builder = ShelfQuery::builder().status_from(january);
    /// ```
    pub fn status_from(mut self, date: NaiveDate) -> Self {
        self.status_from = Some(date);
        self
    }

    /// Sets the latest allowed date for the current status, inclusive.
    ///
    /// ```
    /// use bookshelf_core::ShelfQuery;
    /// use chrono::NaiveDate;
    ///
    /// let january_end = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
    /// let builder = ShelfQuery::builder().status_until(january_end);
    /// ```
    pub fn status_until(mut self, date: NaiveDate) -> Self {
        self.status_until = Some(date);
        self
    }

    /// Validates the criteria and builds a reusable query.
    ///
    /// # Errors
    /// Returns an error if the start date is later than the end date. Either
    /// bound may be omitted, and equal dates select one inclusive day.
    ///
    /// ```
    /// use bookshelf_core::ShelfQuery;
    /// use chrono::NaiveDate;
    ///
    /// let date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    /// let query = ShelfQuery::builder().status_from(date).build().unwrap();
    /// ```
    pub fn build(self) -> Result<ShelfQuery, String> {
        if let (Some(from), Some(until)) = (self.status_from, self.status_until)
            && from > until
        {
            return Err(format!(
                "invalid date range: start date ({from}) is later than end date ({until})"
            ));
        }

        Ok(ShelfQuery {
            statuses: self.statuses,
            authors: self.authors,
            category: self.category,
            title: self.title,
            status_from: self.status_from,
            status_until: self.status_until,
        })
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
