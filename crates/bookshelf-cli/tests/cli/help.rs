use super::bookshelf;

#[test]
fn shows_top_level_help_when_no_command_is_given() {
    let help_flag = bookshelf(&["--help"], None);
    let help_command = bookshelf(&["help"], None);

    let output = bookshelf(&[], None);

    assert!(help_flag.status.success());
    assert!(help_command.status.success());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, String::from_utf8(help_flag.stdout).unwrap());
    assert_eq!(stdout, String::from_utf8(help_command.stdout).unwrap());
}

#[test]
fn shows_top_level_help_without_loading_the_file_option() {
    let file = "tests/fixtures/cli/missing.bookshelf";
    let help = bookshelf(&["--help"], None);

    let output = bookshelf(&["--file", file], None);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(help.stdout).unwrap()
    );
}

#[test]
fn shows_top_level_help_without_loading_the_environment_file() {
    let file = "tests/fixtures/cli/invalid-syntax.bookshelf";
    let help = bookshelf(&["--help"], Some(file));

    let output = bookshelf(&[], Some(file));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(help.stdout).unwrap()
    );
}
