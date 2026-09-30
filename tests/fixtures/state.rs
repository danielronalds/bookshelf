use chrono::NaiveDate;
use shelf::parsing::{Entry, Event};

pub fn added_books() -> Vec<Entry> {
    vec![
        add(1, "Zebra", Some("First note")),
        add(2, "CAFÉ", None),
        add(3, "apple", None),
    ]
}

pub fn history() -> Vec<Entry> {
    vec![
        add(1, "Good Omens", Some("Recommendation")),
        entry(
            2,
            Event::Start {
                title: "good omens".into(),
            },
            Some("Starting"),
        ),
        entry(
            3,
            Event::Read {
                title: "GOOD OMENS".into(),
            },
            Some("Loved it"),
        ),
        entry(
            4,
            Event::Start {
                title: "Good Omens".into(),
            },
            None,
        ),
        entry(
            5,
            Event::Dnf {
                title: "good omens".into(),
            },
            Some("Not now"),
        ),
        entry(
            6,
            Event::Start {
                title: "GOOD OMENS".into(),
            },
            Some("Trying again"),
        ),
        entry(
            7,
            Event::Read {
                title: "Good Omens".into(),
            },
            Some("Finished"),
        ),
        entry(
            8,
            Event::Read {
                title: "Good Omens".into(),
            },
            None,
        ),
    ]
}

pub fn read_without_start() -> Vec<Entry> {
    vec![
        add(1, "Book", None),
        entry(
            2,
            Event::Read {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Start {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            4,
            Event::Dnf {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            5,
            Event::Read {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

pub fn out_of_order_dates() -> Vec<Entry> {
    vec![
        add(3, "Book", None),
        entry(
            1,
            Event::Start {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            2,
            Event::Read {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

pub fn unicode_title() -> Vec<Entry> {
    vec![
        add(1, "CAFÉ", None),
        entry(
            2,
            Event::Read {
                title: "café".into(),
            },
            None,
        ),
    ]
}

pub fn readd() -> Vec<Entry> {
    vec![
        add(1, "BOOK", Some("Old note")),
        entry(
            2,
            Event::Remove {
                title: "book".into(),
            },
            Some("Not interested"),
        ),
        add(3, "Book", Some("New note")),
    ]
}

pub fn shared_and_removed_authors() -> Vec<Entry> {
    vec![
        entry(
            1,
            Event::Add {
                title: "Removed".into(),
                authors: vec!["Shared".into(), "Removed only".into()],
                category: "Fiction".into(),
            },
            None,
        ),
        entry(
            2,
            Event::Add {
                title: "Remaining".into(),
                authors: vec!["Shared".into(), "Remaining".into()],
                category: "Fiction".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Remove {
                title: "Removed".into(),
            },
            None,
        ),
    ]
}

pub fn duplicate_add() -> Vec<Entry> {
    vec![add(1, "Existing", None), add(2, "EXISTING", None)]
}

pub fn missing_events() -> Vec<Entry> {
    vec![
        entry(
            1,
            Event::Start {
                title: "Missing".into(),
            },
            None,
        ),
        entry(
            2,
            Event::Read {
                title: "Missing".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Dnf {
                title: "Missing".into(),
            },
            None,
        ),
        entry(
            4,
            Event::Remove {
                title: "Missing".into(),
            },
            None,
        ),
    ]
}

pub fn double_start() -> Vec<Entry> {
    vec![
        add(1, "Book", None),
        entry(
            2,
            Event::Start {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Start {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

pub fn dnf_unread() -> Vec<Entry> {
    vec![
        add(1, "Book", None),
        entry(
            2,
            Event::Dnf {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

pub fn remove_started() -> Vec<Entry> {
    vec![
        add(1, "Book", None),
        entry(
            2,
            Event::Start {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Remove {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

pub fn remove_read() -> Vec<Entry> {
    vec![
        add(1, "Book", None),
        entry(
            2,
            Event::Read {
                title: "Book".into(),
            },
            None,
        ),
        entry(
            3,
            Event::Remove {
                title: "Book".into(),
            },
            None,
        ),
    ]
}

fn add(day: u32, title: &str, description: Option<&str>) -> Entry {
    entry(
        day,
        Event::Add {
            title: title.into(),
            authors: vec!["Author".into()],
            category: "Fiction:Fantasy".into(),
        },
        description,
    )
}

fn entry(day: u32, event: Event, description: Option<&str>) -> Entry {
    Entry {
        date: NaiveDate::from_ymd_opt(2026, 1, day).unwrap(),
        description: description.map(str::to_owned),
        event,
    }
}
