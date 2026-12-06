# ADR-006 — Protobuf defines versioned agent messages

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Desktop and agent must exchange typed messages with forward/backward
compatibility.

## Decision

All agent messages are defined in Protobuf under `protocols/`, with explicit
versioning and compatibility rules.

## Consequences

- Schema changes follow protobuf compatibility guidelines.
- Breaking changes require a major version bump of the protocol.
- Generated code is checked into the repo or generated in CI.
