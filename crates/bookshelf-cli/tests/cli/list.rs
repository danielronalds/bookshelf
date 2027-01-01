use super::bookshelf;

#[test]
fn list_displays_current_books_sorted_by_title_without_history() {
    let output = bookshelf(
        &["--file", "tests/fixtures/cli/list.bookshelf", "list"],
        None,
    );

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let header = stdout.lines().find(|line| line.contains("Title")).unwrap();
    let apple = stdout.lines().find(|line| line.contains("Apple")).unwrap();
    let mut zebra_rows = stdout.lines().skip_while(|line| !line.contains("Zebra"));
    let zebra = zebra_rows.next().unwrap();
    let zebra_continuation = zebra_rows.next().unwrap();

    assert_eq!(
        header
            .trim_matches('│')
            .split('│')
            .map(str::trim)
            .collect::<Vec<_>>(),
        ["Title", "Author/s", "Category", "Notes", "Status"]
    );
    assert!(!stdout.contains("status_history"));
    assert!(stdout.find("Apple").unwrap() < stdout.find("Zebra").unwrap());
    assert_eq!(
        apple
            .trim_matches('│')
            .split('│')
            .map(str::trim)
            .collect::<Vec<_>>(),
        ["Apple", "Another Author", "Fiction", "", "Unread"]
    );
    assert!(zebra.contains("Terry Pratchett,"));
    assert!(zebra_continuation.contains("Neil Gaiman"));
    assert!(zebra.contains("Finished"));
    assert!(zebra.contains("Read 2026-09-25"));
    assert!(stdout.contains("Bookshelf 2026-09-26"));
    assert!(stdout.contains("2 of 2 books listed"));
}

#[test]
fn list_wraps_long_titles_and_notes() {
    let output = bookshelf(
        &["--file", "tests/fixtures/cli/wrapping.bookshelf", "list"],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let first_row = stdout
        .lines()
        .find(|line| line.contains("A Very Long"))
        .unwrap();
    let continuation = stdout
        .lines()
        .find(|line| line.contains("Needs Wrapping"))
        .unwrap();
    assert!(first_row.contains("A long note that should wrap"));
    assert!(continuation.contains("widening the table"));
}

#[test]
fn list_filters_by_current_status() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--status=read",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
    assert!(stdout.contains("1 of 2 books listed"));
}

#[test]
fn list_uses_current_status_not_history() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--status=started",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
}

#[test]
fn list_accepts_multiple_statuses() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--status=read,unread",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(stdout.contains("Apple"));
}

#[test]
fn list_rejects_invalid_status() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--status=finished",
        ],
        None,
    );

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("finished"));
}

#[test]
fn list_filters_by_category_case_insensitively() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--category=fantasy",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
    assert!(stdout.contains("1 of 2 books listed"));
}

#[test]
fn list_filters_by_authors_case_insensitively_and_accepts_multiple_authors() {
    let file = "tests/fixtures/cli/list.bookshelf";
    let single = bookshelf(&["--file", file, "list", "--authors=neil"], None);
    let multiple = bookshelf(&["--file", file, "list", "--authors=neil,another"], None);

    assert!(single.status.success());
    let single_stdout = String::from_utf8(single.stdout).unwrap();
    assert!(single_stdout.contains("Zebra"));
    assert!(!single_stdout.contains("Apple"));
    assert!(multiple.status.success());
    let multiple_stdout = String::from_utf8(multiple.stdout).unwrap();
    assert!(multiple_stdout.contains("Zebra"));
    assert!(multiple_stdout.contains("Apple"));
}

#[test]
fn list_filters_by_title_case_insensitively() {
    let output = bookshelf(
        &["--file", "tests/fixtures/cli/list.bookshelf", "list", "eBR"],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
    assert!(stdout.contains("1 of 2 books listed"));
}

#[test]
fn list_accepts_a_multiword_title_query() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/wrapping.bookshelf",
            "list",
            "long book",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("A Very Long"));
    assert!(stdout.contains("1 of 1 books listed"));
}

#[test]
fn list_combines_title_query_with_other_filters() {
    let file = "tests/fixtures/cli/list.bookshelf";
    let matching = bookshelf(
        &[
            "--file",
            file,
            "list",
            "--status=read",
            "--category=fantasy",
            "--authors=neil",
            "zeb",
        ],
        None,
    );
    let excluded = bookshelf(&["--file", file, "list", "--status=unread", "zeb"], None);

    assert!(matching.status.success());
    let matching_stdout = String::from_utf8(matching.stdout).unwrap();
    assert!(matching_stdout.contains("Zebra"));
    assert!(matching_stdout.contains("1 of 2 books listed"));
    assert!(excluded.status.success());
    let excluded_stdout = String::from_utf8(excluded.stdout).unwrap();
    assert!(!excluded_stdout.contains("Zebra"));
    assert!(!excluded_stdout.contains("Apple"));
    assert!(excluded_stdout.contains("0 of 2 books listed"));
}

#[test]
fn list_from_filters_by_current_status_date_inclusively() {
    let file = "tests/fixtures/cli/list.bookshelf";
    let boundary = bookshelf(&["--file", file, "list", "--from=2026-09-25"], None);
    let later = bookshelf(&["--file", file, "list", "--from=2026-09-26"], None);

    assert!(boundary.status.success());
    let boundary_stdout = String::from_utf8(boundary.stdout).unwrap();
    assert!(boundary_stdout.contains("Zebra"));
    assert!(boundary_stdout.contains("Apple"));
    assert!(later.status.success());
    let later_stdout = String::from_utf8(later.stdout).unwrap();
    assert!(!later_stdout.contains("Zebra"));
    assert!(later_stdout.contains("Apple"));
    assert!(later_stdout.contains("1 of 2 books listed"));
}

#[test]
fn list_until_filters_by_current_status_date_inclusively_not_history() {
    let file = "tests/fixtures/cli/list.bookshelf";
    let boundary = bookshelf(&["--file", file, "list", "--until=2026-09-25"], None);
    let before_current_status = bookshelf(&["--file", file, "list", "--until=2026-09-24"], None);

    assert!(boundary.status.success());
    let boundary_stdout = String::from_utf8(boundary.stdout).unwrap();
    assert!(boundary_stdout.contains("Zebra"));
    assert!(!boundary_stdout.contains("Apple"));
    assert!(boundary_stdout.contains("1 of 2 books listed"));
    assert!(before_current_status.status.success());
    let earlier_stdout = String::from_utf8(before_current_status.stdout).unwrap();
    assert!(!earlier_stdout.contains("Zebra"));
    assert!(!earlier_stdout.contains("Apple"));
    assert!(earlier_stdout.contains("0 of 2 books listed"));
}

#[test]
fn list_combines_from_and_until_as_an_inclusive_range() {
    let output = bookshelf(
        &[
            "--file",
            "tests/fixtures/cli/list.bookshelf",
            "list",
            "--from=2026-09-25",
            "--until=2026-09-25",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
    assert!(stdout.contains("1 of 2 books listed"));
}

#[test]
fn list_rejects_a_reversed_date_range() {
    let args = [
        "--file",
        "tests/fixtures/cli/list.bookshelf",
        "list",
        "--from=2026-12-31",
        "--until=2026-01-01",
    ];

    let output = bookshelf(&args, None);

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("start date (2026-12-31) is later than end date (2026-01-01)"));
}

#[test]
fn list_accepts_file_from_environment() {
    let output = bookshelf(&["list"], Some("tests/fixtures/cli/list.bookshelf"));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8(output.stdout).unwrap().contains("Zebra"));
}

#[test]
fn list_reports_missing_file_and_invalid_ledger() {
    let cases: &[(&[&str], Option<&str>, &str)] = &[
        (&["list"], None, "BOOKSHELF_FILE"),
        (&["list"], Some(""), "a file is required"),
        (
            &[
                "list",
                "--file",
                "tests/fixtures/cli/invalid-syntax.bookshelf",
            ],
            None,
            "line 3",
        ),
    ];

    for (args, environment_file, expected_error) in cases {
        let output = bookshelf(args, *environment_file);

        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected_error));
    }
}
