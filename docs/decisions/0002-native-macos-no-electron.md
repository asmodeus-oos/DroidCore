# 0002 — Native macOS only, no Electron/webview

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

Cross-platform shells (Electron, webview) add weight, attack surface, and
inconsistent native feel. DroidCore targets macOS desktop users who expect a
native app.

## Decision

The macOS app is built with SwiftUI/AppKit via Swift Package Manager. No
Electron, webview, or browser shell is permitted.

## Consequences

- UI work uses SwiftUI/AppKit primitives and design tokens.
- No HTML/CSS/JS in the desktop app.
- Web-based tooling is out of scope.
