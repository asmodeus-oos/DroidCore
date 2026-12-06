# Product Boundaries

This document defines platform support, scope, and requirement priority for
DroidCore. Values marked **Proposed** are recommendations to be confirmed.

## Minimum macOS version

- **Proposed baseline: macOS 14 (Sonoma).** Required for current SwiftUI APIs
  and modern ADB tooling. macOS 13 may be considered later if demand exists.

## CPU architecture

- **Proposed: both Intel and Apple Silicon** via a universal binary for the
  first release. Intel support may be dropped in a later major version.

## Minimum Android API level

- **Proposed: API 24 (Android 7.0)** as the minimum for the companion agent.
- Tested Android versions for initial release: Android 10, 11, 12, 13, 14, 15.
- Older/newer versions are best-effort.

## Supported ADB workflows

- USB ADB (wired).
- Wireless ADB (pairing + connect over Wi-Fi).
- ADB over network (manual host/port).
- Companion-agent-assisted operations where available.

## Initial supported manufacturers

- Google (Pixel)
- Samsung
- Xiaomi / Redmi / POCO
- OnePlus
- Oppo / Realme
- Motorola
- Sony
- Huawei / Honor (best-effort, no Google services assumed)

Manufacturer-specific quirks are handled via capability detection (ADR-010).

## Feature parity definition

"Feature parity" means each reference feature from Windows/Mobile tooling maps
to a DroidCore feature with equivalent or better capability, or is explicitly
deferred with a documented reason. Parity is tracked per feature in the roadmap.

## Traceability

Requirements are tracked as GitHub issues labeled P0–P3. Implementation tasks
and tests reference the requirement ID (e.g. `REQ-...`) so that every
requirement is traceable to code and tests.

## Requirement priority

Each requirement is labeled:

- **P0** — must ship in the first release; blocking.
- **P1** — important; ship in first or second release.
- **P2** — nice-to-have; scheduled.
- **P3** — future/optional.

## Guaranteed vs capability-dependent functionality

- **Guaranteed (ADB-only):** device info, file operations, app list/install/
  uninstall, process list, logcat, screenshots, basic permissions.
- **Capability-dependent:** root-only operations, Shizuku-gated operations,
  manufacturer-specific features, wireless debugging on older Android versions.

## Product glossary

- **ADB:** Android Debug Bridge, the transport for device communication.
- **AppOps:** Android app operations permission system.
- **User profiles:** Android multi-user/profile system.
- **Shizuku:** A service providing elevated ADB-level access without root.
- **Root:** Superuser access on the device.
- **APK:** Android application package.
- **APKS / XAPK:** Split APK bundles.
- **Package state:** installed/enabled/disabled/frozen/hidden states of a package.
- **Capability detection:** Runtime detection of device features (ADR-010).
- **Destructive action:** Any operation that deletes, uninstalls, or modifies
  device state (ADR-011).
