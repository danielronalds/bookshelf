use std::error::Error;

use bookshelf_core::{Bookshelf, LedgerError, ShelfQuery, Status, StatusFilter};
use chrono::NaiveDate;

const LEDGER: &str = r#"2026-01-06 Add "Zebra" by "Other Author" to Fiction:Fantasy
2026-01-03 Read "Zebra"
2026-01-01 Add "CAFÉ" by "Ada Reader", "Bert Reader" to Fiction:Fantasy
2026-01-02 Read "café"
2026-01-01 Add "apple" by "Ada Reader" to Fiction:Fantasy
2026-01-03 Start "apple"
2026-01-01 Add "History" by "Ada Reader" to Nonfiction
2026-01-02 Read "History"
2026-01-01 Add "Older Fantasy" by "Bert Reader" to Fiction:Fantasy
2026-01-01 Read "Older Fantasy"
"#;

#[test]
fn loads_the_current_shelf_and_its_metadata() {
    let text = String::from(LEDGER);

    let shelf = Bookshelf::from_ledger(&text).unwrap();
    drop(text);

    let titles: Vec<_> = shelf
        .books()
        .iter()
        .map(|book| book.title.as_str())
        .collect();
    assert_eq!(
        titles,
        ["apple", "CAFÉ", "History", "Older Fantasy", "Zebra"]
    );
    assert_eq!(
        shelf.books()[1].status,
        Status::Read {
            date: date(2),
            notes: None
        }
    );
    assert_eq!(
        shelf.authors(),
        ["Ada Reader", "Bert Reader", "Other Author"]
    );
    assert_eq!(shelf.categories(), ["Fiction:Fantasy", "Nonfiction"]);
    assert_eq!(shelf.last_updated(), date(6));
}

#[test]
fn combines_criteria_and_yields_borrowed_books_in_shelf_order() {
    let shelf = Bookshelf::from_ledger(LEDGER).unwrap();
    let query = ShelfQuery::builder()
        .statuses([StatusFilter::Read, StatusFilter::Started])
        .authors(["ADA", "BERT"])
        .category("FANTASY")
        .status_from(date(2))
        .status_until(date(3))
        .build()
        .unwrap();

    let mut matches = shelf.matching(&query);

    assert!(std::ptr::eq(matches.next().unwrap(), &shelf.books()[0]));
    assert!(std::ptr::eq(matches.next().unwrap(), &shelf.books()[1]));
    assert_eq!(matches.next(), None);
}

#[test]
fn matches_unicode_title_substrings_and_yields_references_tied_to_the_shelf() {
    let shelf = Bookshelf::from_ledger(LEDGER).unwrap();

    let matches: Vec<_> = {
        let query = ShelfQuery::builder().title("afé").build().unwrap();
        shelf.matching(&query).collect()
    };

    assert_eq!(matches, [&shelf.books()[1]]);
}

#[test]
fn filters_by_current_status_and_allows_replacing_or_clearing_criteria() {
    let text = r#"2026-01-01 Add "Book" by "Author"
2026-01-02 Read "Book"
2026-01-03 Start "Book"
"#;
    let shelf = Bookshelf::from_ledger(text).unwrap();
    let unrestricted = ShelfQuery::builder().build().unwrap();
    let old_status = ShelfQuery::builder().status_until(date(2)).build().unwrap();
    let replaced = ShelfQuery::builder()
        .statuses([StatusFilter::Read])
        .statuses([StatusFilter::Started])
        .authors(["Unknown"])
        .authors(std::iter::empty::<&str>())
        .build()
        .unwrap();

    assert_eq!(shelf.matching(&old_status).count(), 0);
    assert_eq!(shelf.matching(&replaced).count(), 1);
    assert_eq!(shelf.matching(&unrestricted).count(), 1);
}

#[test]
fn rejects_a_reversed_status_date_range_when_building_a_query() {
    let builder = ShelfQuery::builder()
        .status_from(date(3))
        .status_until(date(2));

    let result = builder.build();

    assert!(result.is_err());
}

#[test]
fn keeps_structured_errors_and_reports_syntax_before_invalid_history() {
    let invalid_history = "# Comment\n2026-01-01 Read \"Missing\"\n";
    let invalid_syntax = format!("{invalid_history}\nbad syntax\n");

    let history_error = Bookshelf::from_ledger(invalid_history).unwrap_err();
    let syntax_error = Bookshelf::from_ledger(&invalid_syntax).unwrap_err();

    assert!(matches!(&history_error, LedgerError::History(error) if error.entry_index == 1));
    assert_eq!(
        history_error.to_string(),
        "entry 1 (Missing): book not found"
    );
    assert!(history_error.source().is_some());
    assert!(matches!(&syntax_error, LedgerError::Syntax(error) if error.line == 4));
    assert!(syntax_error.to_string().starts_with("line 4:"));
    assert!(syntax_error.source().is_some());
}

#[test]
fn distinguishes_a_valid_empty_shelf_from_an_empty_ledger() {
    let text = "2026-01-01 Add \"Book\" by \"Author\"\n2026-01-02 Remove \"Book\"\n";

    let shelf = Bookshelf::from_ledger(text).unwrap();
    let error = Bookshelf::from_ledger("# No entries\n").unwrap_err();

    assert!(shelf.books().is_empty());
    assert!(shelf.authors().is_empty());
    assert!(shelf.categories().is_empty());
    assert_eq!(shelf.last_updated(), date(2));
    assert!(
        matches!(error, LedgerError::History(error) if error.reason == "ledger has no entries")
    );
}

fn date(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, day).unwrap()
}
