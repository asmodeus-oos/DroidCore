# ADB Lifecycle

Implemented in `crates/adb-engine`.

## Locate

- Search `DROIDCORE_ADB_HOME`, `PATH`, and common macOS locations.
- Returns `AdbLocation { path, source }` (managed/system/configured).

## Integrity

- SHA-256 of the executable compared against the pinned checksum
  (`integrity::EXPECTED_SHA256`). Unpinned checksums report `Unpinned`.

## Version

- Run `adb version` and parse major/minor.

## Server

- `detect()`: probe via `adb devices`.
- `start()`: `adb start-server`.
- `ensure()`: detect then start if needed.
- `restart(consent)`: kill + start, requires explicit consent to avoid
  killing a server owned by another app.

## Diagnostics

- `AdbDiagnostics` collects path, source, version, integrity, server state.

## Records

- ADB executable path and version are recorded in diagnostics for support.
