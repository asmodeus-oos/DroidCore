# Third-Party Notices

This file inventories third-party dependencies used by DroidCore. Licenses
must be respected; full license texts are available in each dependency's
repository.

## Rust crates (workspace)

- serde (MIT/Apache-2.0)
- tokio (MIT)
- thiserror (MIT/Apache-2.0)
- anyhow (MIT/Apache-2.0)
- tracing (MIT)
- tracing-subscriber (MIT)
- rusqlite (MIT)
- prost (Apache-2.0)
- prost-types (Apache-2.0)

## Swift packages

- None currently (SwiftUI/AppKit are system frameworks).

## Android libraries

- AndroidX Compose, lifecycle, navigation, Room, DataStore, WorkManager
  (Apache-2.0)
- AndroidX security-crypto (Apache-2.0)
- Kotlin coroutines (Apache-2.0)
- JUnit (EPL-1.0)

## Bundled binaries

- ADB platform-tools (Google, proprietary; see dependency-management.md)
- scrcpy (Apache-2.0)

## Notes

- Update this file when adding or removing dependencies.
- SBOM generation in CI provides an automated inventory.
