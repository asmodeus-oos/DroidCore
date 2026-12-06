# Database Foundation

Implemented in `crates/droidcore-persistence`.

## Features

- Database initialization with WAL journal mode, foreign keys, busy timeout.
- Schema version table and migration runner with rollback on failure.
- Backup-before-migration strategy.
- Integrity check (`PRAGMA integrity_check`).
- Corruption recovery guidance.

## Configuration

- Journal mode: WAL.
- Foreign keys: enabled.
- Busy timeout: 30s.

## Recovery

See `corruption_recovery_guidance()`.
