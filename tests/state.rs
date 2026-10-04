#[path = "fixtures/state.rs"]
mod fixtures;

use std::collections::HashSet;

use bookshelf::state::{Book, StateError, Status, build_bookshelf};
use chrono::NaiveDate;
use tabled::Tabled;

#[test]
fn book_table_fields_join_authors_and_omit_status_history() {
    let book = Book {
        title: "Good Omens".into(),
        authors: vec!["Terry Pratchett".into(), "Neil Gaiman".into()],
        category: "Fiction".into(),
        notes: None,
        status: Status::Read {
            date: date(2),
            notes: None,
        },
        status_history: vec![Status::Unread {
            date: date(1),
            notes: None,
        }],
    };

    let headers = Book::headers();
    let fields = book.fields();

    assert_eq!(
        headers,
        ["Title", "Author/s", "Category", "Notes", "Status"]
    );
    assert_eq!(
        fields,
        [
            "Good Omens",
            "Terry Pratchett, Neil Gaiman",
            "Fiction",
            "",
            "Read 2026-01-02"
        ]
    );
}

#[test]
fn an_empty_ledger_produces_an_error() {
    let entries = [];

    let error = build_bookshelf(&entries).unwrap_err();

    assert_eq!(
        error,
        StateError {
            entry_index: 0,
            title: "ledger".into(),
            reason: "ledger has no entries".into(),
        }
    );
}

#[test]
fn added_books_keep_their_details_and_are_sorted_by_title() {
    let entries = fixtures::added_books();

    let bookshelf = build_bookshelf(&entries).unwrap();

    assert_eq!(
        bookshelf
            .books
            .iter()
            .map(|book| book.title.as_str())
            .collect::<Vec<_>>(),
        ["apple", "CAFÉ", "Zebra"]
    );
    assert_eq!(
        bookshelf.books[2],
        Book {
            title: "Zebra".into(),
            authors: vec!["Author".into()],
            category: "Fiction:Fantasy".into(),
            notes: Some("First note".into()),
            status: Status::Unread {
                date: date(1),
                notes: Some("First note".into())
            },
            status_history: vec![],
        }
    );
}

#[test]
fn transitions_preserve_add_notes_and_prior_statuses_in_ledger_order() {
    let entries = fixtures::history();

    let bookshelf = build_bookshelf(&entries).unwrap();

    assert_eq!(
        bookshelf.books,
        vec![Book {
            title: "Good Omens".into(),
            authors: vec!["Author".into()],
            category: "Fiction:Fantasy".into(),
            notes: Some("Finished".into()),
            status: Status::Read {
                date: date(8),
                notes: None
            },
            status_history: vec![
                Status::Unread {
                    date: date(1),
                    notes: Some("Recommendation".into())
                },
                Status::Started {
                    date: date(2),
                    notes: Some("Starting".into())
                },
                Status::Read {
                    date: date(3),
                    notes: Some("Loved it".into())
                },
                Status::Started {
                    date: date(4),
                    notes: None
                },
                Status::Dnf {
                    date: date(5),
                    notes: Some("Not now".into())
                },
                Status::Started {
                    date: date(6),
                    notes: Some("Trying again".into())
                },
                Status::Read {
                    date: date(7),
                    notes: Some("Finished".into())
                },
            ],
        }]
    );
}

#[test]
fn read_can_follow_unread_or_dnf_without_a_start() {
    let entries = fixtures::read_without_start();

    let bookshelf = build_bookshelf(&entries).unwrap();

    let book = &bookshelf.books[0];

    assert_eq!(
        book.status,
        Status::Read {
            date: date(5),
            notes: None
        }
    );
    assert_eq!(book.status_history.len(), 4);
}

#[test]
fn uses_ledger_order_even_when_dates_are_out_of_order() {
    let entries = fixtures::out_of_order_dates();

    let bookshelf = build_bookshelf(&entries).unwrap();

    let book = &bookshelf.books[0];

    assert_eq!(
        book.status,
        Status::Read {
            date: date(2),
            notes: None
        }
    );
    assert_eq!(
        book.status_history,
        [
            Status::Unread {
                date: date(3),
                notes: None
            },
            Status::Started {
                date: date(1),
                notes: None
            },
        ]
    );
}

#[test]
fn matches_unicode_titles_case_insensitively_without_changing_the_display_title() {
    let entries = fixtures::unicode_title();

    let bookshelf = build_bookshelf(&entries).unwrap();

    assert_eq!(bookshelf.books[0].title, "CAFÉ");
    assert_eq!(
        bookshelf.books[0].status,
        Status::Read {
            date: date(2),
            notes: None
        }
    );
}

#[test]
fn remove_deletes_an_unread_book_and_a_later_add_starts_fresh() {
    let entries = fixtures::readd();

    let bookshelf = build_bookshelf(&entries).unwrap();

    assert_eq!(bookshelf.books.len(), 1);
    assert_eq!(bookshelf.books[0].title, "Book");
    assert_eq!(bookshelf.books[0].notes.as_deref(), Some("New note"));
    assert_eq!(
        bookshelf.books[0].status,
        Status::Unread {
            date: date(3),
            notes: Some("New note".into())
        }
    );
    assert!(bookshelf.books[0].status_history.is_empty());
    assert_eq!(bookshelf.authors, HashSet::from(["Author".into()]));
}

#[test]
fn authors_are_deduplicated_across_remaining_books() {
    let entries = fixtures::shared_and_removed_authors();

    let bookshelf = build_bookshelf(&entries).unwrap();

    assert_eq!(
        bookshelf.authors,
        HashSet::from(["Shared".into(), "Remaining".into()])
    );
}

#[test]
fn duplicate_add_reports_the_entry_index_title_and_reason() {
    let entries = fixtures::duplicate_add();

    let error = build_bookshelf(&entries).unwrap_err();

    assert_eq!(
        error,
        StateError {
            entry_index: 2,
            title: "EXISTING".into(),
            reason: "book already exists".into(),
        }
    );
}

#[test]
fn events_for_missing_books_report_the_title_and_reason() {
    let entries = fixtures::missing_events();

    let errors = entries
        .iter()
        .map(|entry| build_bookshelf(std::slice::from_ref(entry)).unwrap_err())
        .collect::<Vec<_>>();

    for error in errors {
        assert_eq!(error.entry_index, 1);
        assert_eq!(error.title, "Missing");
        assert_eq!(error.reason, "book not found");
    }
}

#[test]
fn rejects_start_when_started_dnf_unless_started_and_remove_unless_unread() {
    let scenarios = [
        (fixtures::double_start(), "book is already started", 3),
        (fixtures::dnf_unread(), "book must be started to DNF", 2),
        (
            fixtures::remove_started(),
            "only unread books can be removed",
            3,
        ),
        (
            fixtures::remove_read(),
            "only unread books can be removed",
            3,
        ),
    ];

    let errors = scenarios
        .iter()
        .map(|(entries, _, _)| build_bookshelf(entries).unwrap_err())
        .collect::<Vec<_>>();

    for ((_, reason, index), error) in scenarios.into_iter().zip(errors) {
        assert_eq!(error.entry_index, index);
        assert_eq!(error.title, "Book");
        assert_eq!(error.reason, reason);
    }
}

fn date(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, day).unwrap()
}
