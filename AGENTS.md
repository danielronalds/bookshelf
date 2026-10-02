# Summary

Bookshelf is a Rust CLI for keeping and querying an append-only, plain-text ledger of books to read and books read. Dated events record changes to each book's reading status, forming a history from which the current bookshelf can be derived.

# Project vision

See [VISION.md](VISION.md) for the project's motivation, intended ledger format, queries and technical direction.

# Bookshelf conventions

- Keep `parsing` responsible for text syntax and `state` responsible for applying entries in file order and validating transitions. Put each module's public data types in `types.rs`.
- Prefer pure, readable functions, descriptive names and space after guard clauses. Comment non-obvious rules rather than narrating code. Document public library functions with runnable examples.
- Preserve titles as written in `Add`, match them using Unicode lowercase, and sort books by title only when returning a `Bookshelf`.
- Write tests first against public behaviour. Separate arrange, act and assert with blank lines.
- Parser tests use `.bookshelf` files in `tests/fixtures/parsing/`. State tests use Rust `Vec<Entry>` fixtures in `tests/fixtures/state.rs` and must not call the parser.
- Run `cargo fmt --check`, `cargo test` and `cargo clippy --all-targets -- -D warnings` before finishing.
