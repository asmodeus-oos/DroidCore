# Architecture Decision Records (ADRs)

ADRs capture significant architectural decisions. Each ADR is a short markdown
file named `NNNN-<slug>.md` with status, context, decision, and consequences.

## Index

- [0000 — Record architecture decisions](0000-record-architecture-decisions.md)
- [0001 — SwiftUI/AppKit are the native macOS presentation layer](0001-swiftui-appkit-presentation.md)
- [0002 — Rust is the desktop execution and domain engine](0002-rust-desktop-execution-engine.md)
- [0003 — Kotlin/Compose is the Android companion implementation](0003-kotlin-compose-android-companion.md)
- [0004 — ADB functionality must work without the companion agent](0004-adb-without-companion-agent.md)
- [0005 — SQLite is the local source of truth](0005-sqlite-source-of-truth.md)
- [0006 — Protobuf defines versioned agent messages](0006-protobuf-versioned-agent-messages.md)
- [0007 — scrcpy is integrated instead of implementing screen streaming](0007-scrcpy-screen-streaming.md)
- [0008 — Shizuku and root are optional capability providers](0008-shizuku-root-optional-providers.md)
- [0009 — Core functionality is offline-first](0009-offline-first-core.md)
- [0010 — Device capabilities are detected, never assumed](0010-detect-never-assume-capabilities.md)
- [0011 — Destructive actions are previewed, confirmed, logged, and verified](0011-destructive-actions-preview-confirm-log-verify.md)
- [0012 — The app does not require administrator privileges for ordinary operation](0012-no-admin-privileges-ordinary-operation.md)
- [0013 — Package recommendations require evidence and device/firmware context](0013-evidence-based-package-recommendations.md)
- [0014 — Swift/Rust bridge uses UniFFI](0014-swift-rust-bridge-choice.md)
