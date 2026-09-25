use chrono::NaiveDate;
use shelf::parsing::{Entry, Event, parse};

#[test]
fn parses_an_added_book() {
    let entries = parse(include_str!("fixtures/single_add.shelf")).unwrap();

    assert_eq!(
        entries,
        vec![Entry {
            date: date(2026, 9, 23),
            description: None,
            event: Event::Add {
                title: "Dungeon Crawler Carl: The Butcher's Masquerade".into(),
                authors: vec!["Matt Dinniman".into()],
                category: "Fiction:SciFi".into(),
            },
        }]
    );
}

#[test]
fn parses_events_descriptions_and_comments_in_file_order() {
    let entries = parse(include_str!("fixtures/events.shelf")).unwrap();

    assert_eq!(
        entries,
        vec![
            Entry {
                date: date(2026, 9, 23),
                description: Some("First impression\nSecond line\n\nLast line".into()),
                event: Event::Add {
                    title: "Good Omens".into(),
                    authors: vec!["Terry Pratchett".into(), "Neil Gaiman".into()],
                    category: "Fiction:Fantasy".into(),
                },
            },
            Entry {
                date: date(2026, 9, 24),
                description: None,
                event: Event::Start {
                    title: "Good Omens".into(),
                },
            },
            Entry {
                date: date(2026, 9, 25),
                description: Some("Excellent".into()),
                event: Event::Read {
                    title: "Good Omens".into(),
                },
            },
            Entry {
                date: date(2026, 9, 22),
                description: None,
                event: Event::Remove {
                    title: "Unwanted book".into(),
                },
            },
            Entry {
                date: date(2026, 9, 26),
                description: None,
                event: Event::Dnf {
                    title: "Another book".into(),
                },
            },
        ]
    );
}

#[test]
fn omitted_category_defaults_to_unknown_and_quoted_text_supports_escapes() {
    let entries = parse(include_str!("fixtures/escapes.shelf")).unwrap();

    assert_eq!(
        entries,
        vec![Entry {
            date: date(2026, 1, 2),
            description: None,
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
fn preserves_blank_lines_within_a_description() {
    let entries = parse(include_str!("fixtures/description_spacing.shelf")).unwrap();

    assert_eq!(
        entries[0].description.as_deref(),
        Some("\nA paragraph\n\nAnother paragraph\n")
    );
}

#[test]
fn empty_files_and_comments_produce_no_entries() {
    assert_eq!(parse("").unwrap(), Vec::<Entry>::new());
    assert_eq!(parse("# A comment\n\n# Another comment\n").unwrap(), vec![]);
    assert_eq!(
        parse(include_str!("fixtures/blank_lines.shelf")).unwrap(),
        vec![]
    );
}

#[test]
fn accepts_dates_without_zero_padded_months_or_days() {
    let entries = parse("2026-9-3 Read \"Good Omens\"\n").unwrap();

    assert_eq!(entries[0].date, date(2026, 9, 3));
}

#[test]
fn reports_the_first_error_with_its_source_line() {
    let error = parse(include_str!("fixtures/invalid_second_entry.shelf")).unwrap_err();

    assert_eq!(error.line, 3);
    assert!(!error.message.is_empty());
}

#[test]
fn rejects_invalid_syntax_without_validating_shelf_state() {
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
        "  Description without an entry",
    ];
    for input in cases {
        let error = parse(input).expect_err(input);
        assert_eq!(error.line, 1, "{input}");
    }

    assert_eq!(parse("2026-01-01 Start \"Not added\"\n").unwrap().len(), 1);
}

#[test]
fn every_event_rejects_unconsumed_text() {
    for event in ["Start", "Read", "Remove", "DNF"] {
        let input = format!("2026-01-01 {event} \"Book\" trailing");
        let error = parse(&input).unwrap_err();
        assert_eq!(error.line, 1, "{input}");
    }

    let error = parse("2026-01-01 Add \"Book\" by \"Author\" to Fiction extra").unwrap_err();
    assert_eq!(error.line, 1);
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}
