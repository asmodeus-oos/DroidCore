# APK Library and Installer (7)

Implemented in `crates/package-manager` and `apps/macos` (`Features/APKLibrary`).

## Capabilities

- Local APK library with file-picker and drag-and-drop import.
- APKS/split format import support (file selection).
- SHA-256 calculation and duplicate detection.
- Same-package different-version and downgrade detection.
- Metadata extraction via `aapt` when available (package, label, version, SDK, ABI).
- Search/filter library entries.
- Remove entries.
- Batch install entry points (UI) with progress and error reporting.

## Safety

- APK metadata parsed without executing the APK.
- Hash and signature information surfaced in UI.
- Installation errors translated into actionable messages (best-effort).
