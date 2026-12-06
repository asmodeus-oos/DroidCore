# Android Companion Agent (16)

Implemented in `apps/android-agent`.

## Foundation

- Native Kotlin application with Compose, Room, DataStore, WorkManager, Android Keystore.
- Structured logging; crash reporting local by default; unit/instrumentation tests.

## Features

- Dashboard, pairing (QR/manual fallback), encrypted session, capability negotiation.
- Agent services (device info, health, telemetry, app events, APK library, file transfer, task scheduler).
- Companion monitoring with package install/remove/update observation and reconciliation.
- Optional Shizuku and root integrations with narrow privileged interfaces and authorization checks.

## Acceptance

- Agent runs without root; pairing authenticated; desktop can revoke access; exposes only available capabilities.
