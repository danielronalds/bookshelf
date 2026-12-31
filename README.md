# bookshelf

A personal library tool written in Rust.

## Getting started

You need a Rust toolchain (edition 2024). Clone the repository and run the CLI:

```bash
git clone https://github.com/danielronalds/bookshelf.git
cd bookshelf
cargo run -p bookshelf-cli -- --help
```

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The workspace is split into crates under `crates/`:

- `bookshelf-cli` — command-line interface
- `bookshelf-core` — core library logic
- `bookshelf-db` — database layer
- `bookshelf-tui` — terminal user interface

See [AGENTS.md](AGENTS.md) for project conventions.
