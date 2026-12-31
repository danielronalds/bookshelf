use super::bookshelf;

#[test]
fn authors_lists_authors_in_alphabetical_order() {
    let output = bookshelf(
        &["--file", "tests/fixtures/cli/list.bookshelf", "authors"],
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
    let output = bookshelf(
        &["--file", "tests/fixtures/cli/list.bookshelf", "categories"],
        None,
    );

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Fiction\nFiction:Fantasy\n"
    );
}
