# 0003 — Rust core + Swift UI + Kotlin agent

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

We need a high-performance, safe core; a native macOS UI; and an on-device
Android agent for privileged operations.

## Decision

- Core logic and engines live in Rust crates (memory safety, performance).
- macOS UI is SwiftUI, talking to Rust via a bridge (UniFFI or FFI).
- Android-side operations use a Kotlin companion agent.
- Persistence uses SQLite with versioned migrations.
- The system is offline-first; network is never required for core features.

## Consequences

- Three toolchains must be maintained (Rust, Swift, Kotlin).
- Interop boundaries (Rust/Swift, Rust/Kotlin via agent protocol) need
  explicit versioned protocols in `protocols/`.
- Builds are verified per-component in CI.
