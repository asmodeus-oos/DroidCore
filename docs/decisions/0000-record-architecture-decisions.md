# 0000 — Record architecture decisions

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

DroidCore is a multi-component project (Rust core, Swift macOS UI, Kotlin
Android agent). Significant decisions need to be recorded so future contributors
understand why choices were made.

## Decision

We will use Architecture Decision Records (ADRs) stored in `docs/decisions/`,
numbered sequentially, with status `Proposed`/`Accepted`/`Deprecated`/`Superseded`.

## Consequences

- Every significant architectural change adds an ADR.
- ADRs are immutable once accepted; supersede with a new ADR rather than editing.
- ADR-001..ADR-013 capture the core product/engineering decisions.
