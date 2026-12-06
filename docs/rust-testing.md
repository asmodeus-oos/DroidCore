# Rust Testing Conventions

- Unit tests live alongside code in `#[cfg(test)] mod tests` within each crate.
- Integration tests live in `tests/` or `integration-tests/`.
- Test names describe behavior: `fn <subject>_<expected>()`.
- Use `assert_eq!` / `assert!` with descriptive messages.
- Run with `cargo test --workspace`.
- CI runs `cargo test --workspace` and fails on any failure.
- New crates should include at least one smoke test.
