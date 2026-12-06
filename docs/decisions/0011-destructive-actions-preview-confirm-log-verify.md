# ADR-011 — Destructive actions are previewed, confirmed, logged, and verified

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Destructive operations (delete, uninstall, permission changes) can cause data
loss.

## Decision

Every destructive action must be previewed, explicitly confirmed by the user,
logged, and verified after execution. Rollback behavior is documented.

## Consequences

- Extra UX steps for destructive ops.
- Audit trail for all destructive actions.
- Tests required for success and failure modes.
