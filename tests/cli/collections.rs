use super::shelf;

#[test]
fn authors_lists_authors_in_alphabetical_order() {
    let output = shelf(
        &["--file", "tests/fixtures/cli/list.shelf", "authors"],
        None,
    );

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Another Author\nNeil Gaiman\nTerry Pratchett\n"
    );
}

#[test]
fn categories_lists_categories_in_alphabetical_order() {
    let output = shelf(
        &["--file", "tests/fixtures/cli/list.shelf", "categories"],
        None,
    );

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Fiction\nFiction:Fantasy\n"
    );
}
