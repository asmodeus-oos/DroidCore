# ADR-009 — Core functionality is offline-first

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Users operate in environments without network access; device management must
not depend on cloud services.

## Decision

Core functionality works fully offline. Network access is never required for
baseline device management.

## Consequences

- No mandatory cloud dependencies.
- Updates/checks are opt-in and non-blocking.
- Local data remains authoritative.
