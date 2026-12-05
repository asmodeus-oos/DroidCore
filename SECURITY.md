# Security Policy

## Supported versions

DroidCore is in early development (0.x). Only the latest commit on `main` is
supported. Once versioned releases begin, supported versions will be listed here.

## Reporting a vulnerability

Please do **not** open a public issue for security vulnerabilities.

Report vulnerabilities privately to the maintainer via GitHub's private
vulnerability reporting (Security tab -> "Report a vulnerability") on the
DroidCore repository, or by email to the maintainer.

Include:

- A description of the issue and its impact.
- Steps to reproduce or a proof of concept.
- The affected component (crate, macOS app, Android agent, protocol).
- Any suggested mitigation.

You will receive an acknowledgment within 7 days. We aim to provide a fix or
mitigation within 30 days for confirmed issues.

## Security considerations

DroidCore performs destructive device operations (file deletion, app
uninstall, package changes, permission changes). These require:

- Tests covering the operation and its failure modes.
- Documented rollback behavior.
- Explicit user confirmation in the UI before execution.
- No silent fallbacks that destroy data.

See [docs/governance.md](docs/governance.md) for the full rule.
