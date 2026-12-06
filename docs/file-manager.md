# File Manager and Transfer Engine (12)

Implemented in `crates/file-engine` and `apps/macos` (`Features/Files`).

## Capabilities

- Accessible storage roots; directory listing; metadata.
- Upload/download/batch transfers with progress, cancellation, retry.
- Checksum verification; conflict handling; rename/mkdir/delete/copy/move where supported.
- Transfer queue/history; storage permission explanations; scoped-storage handling.
- Restricted directories reported as restricted.

## Acceptance

- Transfers cancellable/retriable; completed transfers checksum-verified; restricted dirs reported.
