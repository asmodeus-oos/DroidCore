# ADR-005 — SQLite is the local source of truth

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

DroidCore is offline-first and needs durable local state for devices, packages,
history, and settings.

## Decision

SQLite (with versioned migrations) is the local source of truth. No network
service is required for core data.

## Consequences

- Schema changes require migrations and a version bump.
- Backups/restores operate on the SQLite database.
- Concurrency handled via SQLite WAL where appropriate.
