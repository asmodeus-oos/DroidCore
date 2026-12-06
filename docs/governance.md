# Governance

## Branch policy

- `main` is the default and protected branch. It must always build (Rust + macOS).
- Feature work happens on short-lived branches named `feat/<slug>`, `fix/<slug>`,
  `docs/<slug>`, `refactor/<slug>`, `chore/<slug>`.
- Release branches: `release/x.y` for a release line; hotfixes branch from the
  release branch as `hotfix/<slug>`.
- Do not push directly to `main`; use pull requests.

## Semantic versioning

- Versions follow `MAJOR.MINOR.PATCH` (SemVer 2.0.0).
- While in 0.x, breaking changes may occur in minor versions; patch versions are
  bug fixes only.
- Tag releases as `vX.Y.Z` on the release branch.

## Commit-message convention

Conventional Commits:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`,
`chore`, `revert`. Scope is optional (e.g. `crates/adb-engine`, `macos`).

Subject: imperative, lowercase, no trailing period, max 72 chars.

## Commit granularity

- Each logical change is committed separately. Do not batch unrelated changes
  into a single commit or hold changes to push as one large commit.
- A commit should be reviewable on its own and leave the build green.
- Prefer small, focused commits over large mixed commits.

## Code-review requirements

- At least one approving review before merge.
- CI/build must pass (Rust workspace + macOS SPM build).
- Changes touching destructive device operations require tests and documented
  rollback behavior (see below).
- Reviewers check for: main-thread I/O, silent catches, format/protocol
  breakage, scope creep.

## Destructive device operations rule

Any operation that can delete, uninstall, modify permissions, change packages,
or otherwise alter device state must:

1. Have automated tests covering success and failure modes.
2. Document rollback behavior in the PR and, where applicable, in code comments.
3. Require explicit user confirmation in the UI before execution.
4. Never silently destroy data; on partial failure, preserve the original and
   surface the error.
5. Use atomic replace (write to temp, then move) rather than delete-then-rename.

## Repository visibility and license

- Visibility: private (default for early development).
- License: MIT (see [LICENSE](../LICENSE)).
