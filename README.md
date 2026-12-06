# DroidCore

Native macOS Android device management platform: a SwiftUI macOS application backed
by a Rust core and a Kotlin Android agent. Offline-first, modular monorepo.
No Electron, no webview, no browser shell.

## Product purpose

DroidCore provides a native macOS desktop for managing Android devices over ADB and
a companion on-device agent: device inspection, file operations, app/package
management, process control, permissions, diagnostics, debloating, automation,
and monitoring. All work happens locally; the app is designed to operate without
network access.

## Supported platforms

- **Host (desktop):** macOS (native SwiftUI/AppKit), built with Swift Package
  Manager. Target: macOS 14+.
- **Core:** Rust workspace (stable toolchain), built with Cargo.
- **Agent (on device):** Android (Kotlin), minSdk/targetSdk per the agent module.
- **Transport:** ADB (local USB or wireless) plus an on-device Kotlin agent.

## Repository layout

```
Cargo.toml              # Rust workspace root
crates/                 # Rust crates (one per engine/domain)
apps/macos/             # SwiftUI macOS app (Swift Package Manager)
apps/android-agent/     # Kotlin Android companion agent
protocols/              # Wire/IPC protocol definitions
database/               # SQLite migrations and schema
docs/                   # Project documentation and ADRs
.github/                # Issue/PR templates
```

## Setup status

Phase 01 foundation scaffolded:

- Rust workspace with modular crates (adb, device, package, file, process,
  permission, debloat, diagnostics, monitoring, automation, task, database,
  agent-protocol, droidcore-core).
- SwiftUI macOS application built with Swift Package Manager (navigation shell,
  design tokens).
- Local Git repository initialized and committed.

Not yet implemented: ADB engine, Rust/Swift bridge, Android agent, SQLite
migrations, real feature modules, GitHub remote.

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

## Documentation

- [Governance](docs/governance.md) — branch policy, versioning, commits, review.
- [Product boundaries](docs/product-boundaries.md) — platform support, scope,
  priorities, glossary.
- [Architecture decisions](docs/decisions/) — ADRs.
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License

MIT — see [LICENSE](LICENSE).
