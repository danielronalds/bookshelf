# Summary

Bookshelf is a Rust CLI for keeping and querying an append-only, plain-text ledger of books to read and books read. Dated events record changes to each book's reading status, forming a history from which the current bookshelf can be derived.

# Bookshelf conventions

- Put each module's public data types in `types.rs`.
- Prefer pure, readable functions, descriptive names and space after guard clauses. Use comments to explain non-obvious rules.
- Write tests first against public behaviour. Separate arrange, act and assert with blank lines.
- Run `cargo fmt --check`, `cargo test` and `cargo clippy --all-targets -- -D warnings` before finishing.
