use super::shelf;

#[test]
fn list_displays_current_books_sorted_by_title_without_history() {
    let output = shelf(&["--file", "tests/fixtures/cli/list.shelf", "list"], None);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let header = stdout.lines().find(|line| line.contains("Title")).unwrap();
    let apple = stdout.lines().find(|line| line.contains("Apple")).unwrap();
    let zebra = stdout.lines().find(|line| line.contains("Zebra")).unwrap();

    assert!(header.contains("Authors"));
    assert!(header.contains("Category"));
    assert!(header.contains("Description"));
    assert!(header.contains("Status"));
    assert!(!stdout.contains("status_history"));
    assert!(stdout.find("Apple").unwrap() < stdout.find("Zebra").unwrap());
    assert!(apple.contains("Another Author"));
    assert!(apple.contains("Unread"));
    assert!(zebra.contains("Terry Pratchett, Neil Gaiman"));
    assert!(zebra.contains("A recommendation"));
    assert!(zebra.contains("Read"));
    assert!(!stdout.contains("Beginning"));
    assert!(!stdout.contains("Finished"));
    assert!(!stdout.contains("Started"));
}

#[test]
fn list_filters_by_current_status() {
    let output = shelf(
        &[
            "--file",
            "tests/fixtures/cli/list.shelf",
            "list",
            "--status=read",
        ],
        None,
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Zebra"));
    assert!(!stdout.contains("Apple"));
}

#[test]
fn list_uses_current_status_not_history() {
    let output = shelf(
        &[
            "--file",
            "tests/fixtures/cli/list.shelf",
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
    let output = shelf(
        &[
            "--file",
            "tests/fixtures/cli/list.shelf",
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
    let output = shelf(
        &[
            "--file",
            "tests/fixtures/cli/list.shelf",
            "list",
            "--status=finished",
        ],
        None,
    );

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("finished"));
}

#[test]
fn list_accepts_file_from_environment() {
    let output = shelf(&["list"], Some("tests/fixtures/cli/list.shelf"));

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
        (&["list"], None, "SHELF_FILE"),
        (
            &[
                "list",
                "--file",
                "tests/fixtures/parsing/invalid_second_entry.shelf",
            ],
            None,
            "line 3",
        ),
    ];

    for (args, environment_file, expected_error) in cases {
        let output = shelf(args, *environment_file);

        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected_error));
    }
}
