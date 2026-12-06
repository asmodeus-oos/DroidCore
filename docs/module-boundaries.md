# Module Boundaries

This document defines the responsibilities, dependency direction, and public API
stability expectations for each crate in the DroidCore Rust workspace.

## Crate responsibilities

- **droidcore-core** — shared types, traits, errors, configuration, and core
  utilities used by all other crates. No domain logic.
- **adb-engine** — ADB transport: device discovery, connection management,
  command execution, file push/pull over ADB. No higher-level policy.
- **device-manager** — device metadata, capability detection, state tracking,
  device profiles. Depends on adb-engine for transport.
- **package-manager** — APK install/uninstall, package queries, app metadata.
  Depends on adb-engine and device-manager.
- **debloat-engine** — evidence-based package recommendations and removal
  planning. Depends on package-manager and device-manager.
- **permission-engine** — app permissions, AppOps, permission grants/revokes.
  Depends on adb-engine and device-manager.
- **process-manager** — process listing, kill/force-stop, CPU/memory stats.
  Depends on adb-engine and device-manager.
- **file-engine** — file operations over ADB and agent: list, copy, move,
  delete, checksums, archives. Depends on adb-engine.
- **monitoring-engine** — metrics collection, alerts, historical samples.
  Depends on device-manager and process-manager.
- **automation-engine** — scripted task sequences and triggers.
  Depends on task-engine and other engines.
- **agent-protocol** — protobuf message definitions and (de)serialization for
  the desktop/agent channel. No transport logic.
- **task-engine** — task scheduling, progress, cancellation, retry.
  Foundation used by automation and batch operations.
- **database** — SQLite access, migrations, repositories. Source of truth for
  local state. Depends on nothing domain-specific.
- **diagnostics** — logs, crash reports, health checks, troubleshooting.
  Depends on device-manager and adb-engine.

## Dependency direction

Dependencies flow inward toward `droidcore-core` and `database`:

```
automation-engine -> task-engine, (engines)
monitoring-engine -> device-manager, process-manager
debloat-engine -> package-manager, device-manager
package-manager -> adb-engine, device-manager
permission-engine -> adb-engine, device-manager
process-manager -> adb-engine, device-manager
file-engine -> adb-engine
device-manager -> adb-engine, droidcore-core
adb-engine -> droidcore-core
agent-protocol -> droidcore-core
database -> droidcore-core
diagnostics -> device-manager, adb-engine, droidcore-core
task-engine -> droidcore-core
```

- `droidcore-core` and `database` must not depend on any other crate.
- Higher-level engines must not be depended upon by lower-level ones.

## Circular dependencies

- Circular crate dependencies are forbidden. Enforce via `cargo build` and
  review. Consider `cargo-deny` or a workspace lint in CI.

## Public API stability

- Crates in 0.x may change freely; breaking changes require a minor version
  bump and an ADR.
- `droidcore-core` and `agent-protocol` are the most stable; changes there
  ripple widely and require review.
- Each crate exposes a documented public API; internal modules are `pub(crate)`.
