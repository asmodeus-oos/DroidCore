# DroidCore

Native macOS Android device management platform.

## Status
Phase 01 foundation scaffolded:
- Rust workspace with modular crates
- SwiftUI macOS application (Swift Package Manager)
- Monorepo structure per technical specification

## Build

### Rust core
```sh
cargo build
```

### macOS app
```sh
cd apps/macos
swift build
swift run
```
