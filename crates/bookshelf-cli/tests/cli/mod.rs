mod check;
mod collections;
mod list;

use std::process::{Command, Output};

#[test]
fn defaults_to_top_level_help() {
    let invalid_ledger = "tests/fixtures/cli/invalid-syntax.bookshelf";
    let cases: &[(&[&str], Option<&str>)] = &[
        (&[], None),
        (&["--file", invalid_ledger], None),
        (&[], Some(invalid_ledger)),
        (&[], Some("")),
    ];

    for (args, file_from_environment) in cases {
        let expected = bookshelf(&["help"], *file_from_environment);

        let output = bookshelf(args, *file_from_environment);

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(expected.stdout).unwrap()
        );
    }
}

#[cfg(unix)]
#[test]
fn help_uses_bookshelf_even_when_invoked_under_another_name() {
    use std::os::unix::process::CommandExt;

    let expected = String::from_utf8(bookshelf(&[], None).stdout).unwrap();
    let invocations: &[&[&str]] = &[&[], &["help"], &["--help"]];
    assert!(expected.contains("Usage: bookshelf "));

    for args in invocations {
        let output = Command::new(env!("CARGO_BIN_EXE_bookshelf"))
            .arg0("shelf")
            .args(*args)
            .env_remove("BOOKSHELF_FILE")
            .output()
            .unwrap();

        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
}

fn bookshelf(args: &[&str], file_from_environment: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bookshelf"));
    command
        .args(args)
        .env_remove("BOOKSHELF_FILE")
        .env_remove("SHELF_FILE");
    if let Some(file) = file_from_environment {
        command.env("BOOKSHELF_FILE", file);
    }
    command.output().unwrap()
}
