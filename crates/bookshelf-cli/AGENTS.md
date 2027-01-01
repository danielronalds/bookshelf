# Bookshelf CLI conventions

- Use `bookshelf-core` for ledger parsing, validation and filtering. Keep argument handling, file I/O and output formatting in the CLI.
- Test CLI behaviour by invoking the `bookshelf` binary through the shared `bookshelf` helper in `tests/cli/mod.rs`. Store ledger fixtures in `tests/fixtures/cli/`.
