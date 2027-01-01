# Bookshelf core conventions

- Keep `parsing` responsible for text syntax and `state` responsible for applying entries in file order and validating transitions.
- Preserve titles as written in `Add`, match them using Unicode lowercase, and sort books by title only when returning a `Bookshelf`.
- Document public library functions with runnable examples.
- Keep parser fixtures as `.bookshelf` files in `tests/fixtures/parsing/`.
- Keep state tests independent of the parser. Use Rust `Vec<Entry>` fixtures in `tests/fixtures/state.rs`.
