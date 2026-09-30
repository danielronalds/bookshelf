use std::process::{Command, Output};

fn shelf(args: &[&str], file_from_environment: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shelf"));
    command.args(args).env_remove("SHELF_FILE");
    if let Some(file) = file_from_environment {
        command.env("SHELF_FILE", file);
    }
    command.output().unwrap()
}

#[test]
fn check_accepts_files_from_flags_and_the_environment() {
    let cases: &[(&str, &[&str], Option<&str>)] = &[
        (
            "file flag",
            &["--file", "tests/fixtures/parsing/single_add.shelf", "check"],
            None,
        ),
        (
            "environment file",
            &["check"],
            Some("tests/fixtures/parsing/single_add.shelf"),
        ),
        (
            "flag overrides environment",
            &["-f", "tests/fixtures/parsing/single_add.shelf", "check"],
            Some("tests/fixtures/parsing/invalid_second_entry.shelf"),
        ),
    ];

    for (name, args, environment_file) in cases {
        let output = shelf(args, *environment_file);

        assert!(
            output.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn check_reports_errors() {
    let cases: &[(&str, &[&str], Option<&str>, &str)] = &[
        (
            "syntax error",
            &[
                "check",
                "--file",
                "tests/fixtures/parsing/invalid_second_entry.shelf",
            ],
            None,
            "line 3",
        ),
        (
            "invalid book history",
            &["check"],
            Some("tests/fixtures/parsing/events.shelf"),
            "entry 4 (Unwanted book): book not found",
        ),
        ("missing file argument", &["check"], None, "SHELF_FILE"),
        (
            "file read error",
            &["check", "-f", "tests/fixtures/parsing/missing.shelf"],
            None,
            "missing.shelf",
        ),
    ];

    for (name, args, environment_file, expected_error) in cases {
        let output = shelf(args, *environment_file);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{name}: expected failure");
        assert!(stderr.contains(expected_error), "{name}: {stderr}");
    }
}
