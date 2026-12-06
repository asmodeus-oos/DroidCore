# ADR-004 — ADB functionality must work without the companion agent

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Users may not install or may be unable to install the companion agent. Core
device management must still function.

## Decision

All features expressible over ADB work without the companion agent. The agent
adds capabilities but is never a hard dependency for baseline functionality.

## Consequences

- Feature matrix distinguishes ADB-only vs agent-required capabilities.
- No feature is gated solely on agent presence without a documented fallback.
