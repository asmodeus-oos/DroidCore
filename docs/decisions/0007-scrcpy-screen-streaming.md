# ADR-007 — scrcpy is integrated instead of implementing screen streaming

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Implementing low-latency screen streaming from scratch is complex and risky.

## Decision

DroidCore integrates scrcpy for screen mirroring/control rather than
implementing its own streaming pipeline.

## Consequences

- scrcpy binary/dependency must be bundled or discovered.
- Feature set is bounded by scrcpy capabilities.
- Less maintenance burden; faster delivery.
