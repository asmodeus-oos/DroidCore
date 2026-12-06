# Dependency Management

## ADB platform-tools

- **Acquisition:** Google's official Android SDK platform-tools distribution
  (`https://developer.android.com/studio/releases/platform-tools`).
- **Pinned version:** `35.0.2` (update together with `scripts/verify-adb.sh`).
- **Upstream download locations and checksums:** recorded in
  `scripts/verify-adb.sh` and the release notes of each platform-tools build.
- **Integrity:** `scripts/verify-adb.sh <path-to-adb>` verifies the SHA-256
  before use. A mismatch refuses execution.
- **Bundled vs user-installed:** DroidCore prefers a user-installed ADB from
  `PATH` or a configured path. A bundled pinned copy is optional and must pass
  the checksum check.

## scrcpy

- **Packaging:** bundled as an external binary located at runtime; not linked.
- **Pinned version:** `2.4`.
- **License obligations:** Apache License 2.0. Attribution and notice included
  in `THIRD_PARTY_NOTICES.md`.

## Third-party notices

See `THIRD_PARTY_NOTICES.md` for the full inventory of Rust crates, Swift
packages, Android libraries, and bundled binaries with licenses.

## Dependency update automation

- Dependabot configured via `.github/dependabot.yml` for Cargo and Gradle.
- Swift Package dependencies updated manually or via tooling.

## SBOM

- CI generates a software bill of materials from `cargo metadata` and Gradle
  dependency reports. Artifacts are uploaded per build.

## Bundled vs user-installed summary

| Dependency | Bundled | User-installed | Verified |
|---|---|---|---|
| ADB platform-tools | Optional | Preferred (PATH) | Checksum |
| scrcpy | Yes | Optional | Checksum |
| Rust crates | Compiled in | No | Cargo lock |
| Swift packages | Compiled in | No | Package.resolved |
| Android libraries | Compiled in | No | Gradle lock |
