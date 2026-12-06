# ADR-001 — SwiftUI/AppKit are the native macOS presentation layer

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

The desktop app must feel native on macOS and avoid the weight and attack
surface of cross-platform shells.

## Decision

The macOS presentation layer is SwiftUI with AppKit integration where needed.
No Electron, webview, or browser shell is permitted.

## Consequences

- UI work uses SwiftUI/AppKit primitives and design tokens.
- No HTML/CSS/JS in the desktop app.
- Web-based tooling is out of scope.
