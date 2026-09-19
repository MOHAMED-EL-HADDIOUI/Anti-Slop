# Contributing

- Rust: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test --workspace`.
- Python: `ruff check`, `pytest`.
- Web: `pnpm lint`, `pnpm test`.
- No `.unwrap()` in production paths; typed errors with context.
- Every feature: implementation + tests + docs.
