# ADR-008 — Shizuku and root are optional capability providers

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Some operations require elevated privileges; not all devices/users allow root
or Shizuku.

## Decision

Shizuku and root are optional capability providers. Features degrade gracefully
when unavailable.

## Consequences

- Capability detection drives feature availability.
- No hard dependency on root for baseline operation.
- Clear UX for unavailable capabilities.
