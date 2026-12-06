# DroidCore macOS App

SwiftUI macOS application built with Swift Package Manager.

## Requirements

- macOS 14+ (deployment target).
- Xcode (full) recommended for XCTest, app bundling, and asset catalog
  compilation in the IDE. Command Line Tools suffice for `swift build`.
- Swift 5.9+ toolchain.

## Build

```sh
swift build
swift build -c release
swift run
```

## Tests

Tests use XCTest and require full Xcode:

```sh
swift test
```

## Bundle identifier

`com.droidcore.app` (see `Info.plist`). SPM builds a binary; a full `.app`
bundle with `Info.plist` and icon is produced via Xcode or a bundling script.

## Tooling

- `.swift-format` — swift-format configuration.
- `.swiftlint.yml` — SwiftLint configuration.
