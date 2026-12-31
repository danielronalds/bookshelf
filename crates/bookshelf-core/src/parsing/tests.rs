use super::{Entry, Event, parse};
use chrono::NaiveDate;

#[test]
fn parses_an_added_book() {
    let text = include_str!("../../tests/fixtures/parsing/single_add.bookshelf");

    let entries = parse(text).unwrap();

    assert_eq!(
        entries,
        vec![Entry {
            date: date(2026, 9, 23),
            notes: None,
            event: Event::Add {
                title: "Dungeon Crawler Carl: The Butcher's Masquerade".into(),
                authors: vec!["Matt Dinniman".into()],
                category: "Fiction:SciFi".into(),
            },
        }]
    );
}

#[test]
fn parses_events_and_preserves_notes_and_comments_in_file_order() {
    let text = include_str!("../../tests/fixtures/parsing/events.bookshelf");

    let entries = parse(text).unwrap();

    assert_eq!(
        entries,
        vec![
            Entry {
                date: date(2026, 9, 23),
                notes: Some("First impression\nSecond line\n\nLast line".into()),
                event: Event::Add {
                    title: "Good Omens".into(),
                    authors: vec!["Terry Pratchett".into(), "Neil Gaiman".into()],
                    category: "Fiction:Fantasy".into(),
                },
            },
            Entry {
                date: date(2026, 9, 24),
                notes: None,
                event: Event::Start {
                    title: "Good Omens".into(),
                },
            },
            Entry {
                date: date(2026, 9, 25),
                notes: Some("Excellent".into()),
                event: Event::Read {
                    title: "Good Omens".into(),
                },
            },
            Entry {
                date: date(2026, 9, 22),
                notes: None,
                event: Event::Remove {
                    title: "Unwanted book".into(),
                },
            },
            Entry {
                date: date(2026, 9, 26),
                notes: None,
                event: Event::Dnf {
                    title: "Another book".into(),
                },
            },
        ]
    );
}

#[test]
fn omitted_category_defaults_to_unknown_and_quoted_text_supports_escapes() {
    let text = include_str!("../../tests/fixtures/parsing/escapes.bookshelf");

    let entries = parse(text).unwrap();

    assert_eq!(
        entries,
        vec![Entry {
            date: date(2026, 1, 2),
            notes: None,
            event: Event::Add {
                title: "A \"Title\" \\ Guide".into(),
                authors: vec!["A \"Writer\"".into(), "B\\C".into()],
                category: "unknown".into(),
            },
        }]
    );
}

#[test]
fn parses_keywords_regardless_of_ascii_case() {
    let text = r#"2026-01-01 aDd "Good Omens" bY "Terry Pratchett" tO Fiction:Fantasy
2026-01-02 sTaRt "Good Omens"
2026-01-03 rEaD "Good Omens"
2026-01-04 rEmOvE "Another book"
2026-01-05 dNf "Third book"
"#;

    let entries = parse(text).unwrap();

    assert_eq!(entries.len(), 5);
    assert_eq!(
        entries[0].event,
        Event::Add {
            title: "Good Omens".into(),
            authors: vec!["Terry Pratchett".into()],
            category: "Fiction:Fantasy".into(),
        }
    );
    assert!(matches!(entries[1].event, Event::Start { .. }));
    assert!(matches!(entries[2].event, Event::Read { .. }));
    assert!(matches!(entries[3].event, Event::Remove { .. }));
    assert!(matches!(entries[4].event, Event::Dnf { .. }));
}

#[test]
fn preserves_blank_lines_within_notes() {
    let text = include_str!("../../tests/fixtures/parsing/notes_spacing.bookshelf");

    let entries = parse(text).unwrap();

    assert_eq!(
        entries[0].notes.as_deref(),
        Some("\nA paragraph\n\nAnother paragraph\n")
    );
}

#[test]
fn empty_files_and_comments_produce_no_entries() {
    let inputs = [
        "",
        "# A comment\n\n# Another comment\n",
        include_str!("../../tests/fixtures/parsing/blank_lines.bookshelf"),
    ];

    let results = inputs.map(|input| parse(input).unwrap());

    for entries in results {
        assert!(entries.is_empty());
    }
}

#[test]
fn accepts_dates_without_zero_padded_months_or_days() {
    let text = "2026-9-3 Read \"Good Omens\"\n";

    let entries = parse(text).unwrap();

    assert_eq!(entries[0].date, date(2026, 9, 3));
}

#[test]
fn reports_the_first_error_with_its_source_line() {
    let text = include_str!("../../tests/fixtures/parsing/invalid_second_entry.bookshelf");

    let error = parse(text).unwrap_err();

    assert_eq!(error.line, 3);
    assert!(!error.message.is_empty());
}

#[test]
fn rejects_invalid_syntax() {
    let cases = [
        "2026-02-30 Start \"Book\"",
        "not-a-date Read \"Book\"",
        "2026-01-01 Add \"Book\" by",
        "2026-01-01 Add \"Book\" by \"Author\",",
        "2026-01-01 Add \"Book\" by \"Author\" to",
        "2026-01-01 Add \"Book\" by \"Author\" to Two Words",
        "2026-01-01 Add \"Book\" by \"Author\" to \"Fiction\"",
        "2026-01-01 Add \"Book\" by \"Author\" to Fic\"tion",
        "2026-01-01 Start \"Unterminated",
        "2026-01-01 Start \"Bad \\n escape\"",
        "2026-01-01 Read \"Book\" trailing",
        "2026-01-01 Unknown \"Book\"",
    ];
    let errors = cases.map(|input| parse(input).expect_err(input));

    for (input, error) in cases.into_iter().zip(errors) {
        assert_eq!(error.line, 1, "{input}");
    }
}

#[test]
fn reports_notes_without_an_entry() {
    let error = parse("  Notes without an entry").unwrap_err();

    assert_eq!(error.to_string(), "line 1: notes without an entry");
}

#[test]
fn parsing_does_not_validate_shelf_state() {
    let text = "2026-01-01 Start \"Not added\"\n";

    let entries = parse(text).unwrap();

    assert_eq!(entries.len(), 1);
}

#[test]
fn every_event_rejects_unconsumed_text() {
    let inputs = [
        "2026-01-01 Start \"Book\" trailing",
        "2026-01-01 Read \"Book\" trailing",
        "2026-01-01 Remove \"Book\" trailing",
        "2026-01-01 DNF \"Book\" trailing",
        "2026-01-01 Add \"Book\" by \"Author\" to Fiction extra",
    ];

    let errors = inputs.map(|input| parse(input).unwrap_err());

    for (input, error) in inputs.into_iter().zip(errors) {
        assert_eq!(error.line, 1, "{input}");
    }
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}
