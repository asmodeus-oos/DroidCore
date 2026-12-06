# ADR-002 — Rust is the desktop execution and domain engine

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Core logic must be memory-safe, fast, and reusable across the macOS app and
future hosts.

## Decision

All domain logic, engines, and device operations run in Rust crates. The Swift
UI calls into Rust via a versioned bridge (UniFFI/FFI).

## Consequences

- Three toolchains to maintain (Rust, Swift, Kotlin).
- Interop boundaries need explicit versioned protocols in `protocols/`.
- Builds are verified per-component.
