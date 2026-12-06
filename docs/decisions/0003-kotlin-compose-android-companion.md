# ADR-003 — Kotlin/Compose is the Android companion implementation

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Privileged on-device operations (package management, process control, file
access) need a native Android agent.

## Decision

The Android companion agent is implemented in Kotlin with Jetpack Compose.
It communicates with the desktop over a versioned protobuf protocol.

## Consequences

- Agent ships as a separate APK/module.
- Protocol compatibility must be versioned and tested.
- Agent is optional; core ADB features work without it.
