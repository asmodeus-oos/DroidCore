# ADR-012 — The app does not require administrator privileges for ordinary operation

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Requiring admin/root for normal use reduces security and user trust.

## Decision

Ordinary operation does not require administrator privileges. Elevated
privileges are requested only for specific operations that need them.

## Consequences

- Better security posture.
- Some features may be unavailable without elevation.
- Clear permission prompts.
