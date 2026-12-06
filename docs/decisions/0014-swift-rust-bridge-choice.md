# ADR-014 — Swift/Rust bridge uses UniFFI

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

The macOS SwiftUI app must call into the Rust core. Options: hand-written C ABI
with Swift wrappers, or UniFFI-generated bindings.

## Decision

Use UniFFI to generate Swift bindings from a Rust UDL/API. The bridge crate
(`crates/droidcore-bridge`) exposes a stable, documented API that wraps
internal Rust types.

## Consequences

- Less manual FFI boilerplate and safer memory handling.
- Bridge API must remain stable; internal types never leak.
- Async operations use UniFFI's async support or a callback/event model.
- Bridge contract tests verify conversion and type boundaries.
