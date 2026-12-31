use super::bookshelf;
use std::process::Command;

#[test]
fn check_accepts_files_from_flags_and_the_environment() {
    let cases: &[(&str, &[&str], Option<&str>)] = &[
        (
            "file flag",
            &["--file", "tests/fixtures/cli/list.bookshelf", "check"],
            None,
        ),
        (
            "environment file",
            &["check"],
            Some("tests/fixtures/cli/list.bookshelf"),
        ),
        (
            "flag overrides environment",
            &["-f", "tests/fixtures/cli/list.bookshelf", "check"],
            Some("tests/fixtures/cli/invalid-syntax.bookshelf"),
        ),
    ];

    for (name, args, environment_file) in cases {
        let output = bookshelf(args, *environment_file);

        assert!(
            output.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn check_ignores_legacy_shelf_file_environment_variable() {
    let output = Command::new(env!("CARGO_BIN_EXE_bookshelf"))
        .arg("check")
        .env_remove("BOOKSHELF_FILE")
        .env("SHELF_FILE", "tests/fixtures/cli/list.bookshelf")
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("BOOKSHELF_FILE"));
}

#[test]
fn check_reports_errors() {
    let cases: &[(&str, &[&str], Option<&str>, &str)] = &[
        (
            "syntax error",
            &[
                "check",
                "--file",
                "tests/fixtures/cli/invalid-syntax.bookshelf",
            ],
            None,
            "line 3",
        ),
        (
            "invalid book history",
            &["check"],
            Some("tests/fixtures/cli/invalid-history.bookshelf"),
            "entry 1 (Unwanted book): book not found",
        ),
        ("missing file argument", &["check"], None, "BOOKSHELF_FILE"),
        (
            "file read error",
            &["check", "-f", "tests/fixtures/cli/missing.bookshelf"],
            None,
            "missing.bookshelf",
        ),
    ];

    for (name, args, environment_file, expected_error) in cases {
        let output = bookshelf(args, *environment_file);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{name}: expected failure");
        assert!(stderr.contains(expected_error), "{name}: {stderr}");
    }
}
