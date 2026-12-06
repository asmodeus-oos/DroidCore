# ADR-010 — Device capabilities are detected, never assumed

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Android devices vary widely in capabilities, firmware, and OEM behavior.

## Decision

Capabilities are detected at runtime and never assumed from model/manufacturer
alone. Features adapt to detected capabilities.

## Consequences

- Robustness across diverse devices.
- Capability matrix maintained and tested.
- Avoids false feature availability.
