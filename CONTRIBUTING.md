# Contributing to DroidCore

Thanks for your interest in contributing. DroidCore is a native macOS + Rust +
Kotlin project; please read the governance rules before submitting work.

## Getting started

1. Fork the repository and clone your fork.
2. Install toolchains: Rust (stable), Swift 5.9+ (Xcode Command Line Tools), and
   the Android SDK/NDK for the agent module.
3. Build everything locally before making changes:

   ```sh
   cargo build
   cd apps/macos && swift build
   ```

4. Create a feature branch from `main` (see branch policy in
   [docs/governance.md](docs/governance.md)).

## Development rules

- Keep the monorepo modular: one crate per engine/domain; do not collapse crates.
- No Electron, webview, or browser shell. macOS UI is SwiftUI/AppKit only.
- Offline-first: features must work without network access unless explicitly
  documented otherwise.
- No new main-thread I/O in the macOS app; heavy work runs off the main actor.
- No silent catch: destructive or fallible operations return a result and surface
  an error to the user; never treat "file exists" as "operation succeeded".
- Preserve file formats and wire protocols; bump a version/magic only with a
  legacy read path.

## Commit messages

Follow the convention in [docs/governance.md](docs/governance.md): Conventional
Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, ...).

## Pull requests

Open a PR against `main`. Fill out the PR template, including the test and
security checklists. Keep PRs focused on one task.

## Code review

All changes require review per [docs/governance.md](docs/governance.md). Destructive
device operations require tests and documented rollback behavior.

## Reporting issues

Use the bug report and feature request templates in `.github/ISSUE_TEMPLATE/`.
