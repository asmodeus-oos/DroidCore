# DroidCore Documentation

- [Governance](governance.md) — branch policy, semantic versioning, commit
  convention, code review, destructive-operations rule.
- [Rust testing](rust-testing.md) — Rust unit-test conventions.
- [Dependency management](dependency-management.md) — ADB, scrcpy, SBOM,
  update automation.
- [Module boundaries](module-boundaries.md) — crate responsibilities and
  dependency direction.
- [Shared domain types](shared-domain-types.md) — IDs, enums, capabilities,
  errors, provenance, time, redaction.
- [Swift/Rust boundary](swift-rust-boundary.md) — bridge contract and rules.
- [Command execution contract](command-execution-contract.md) — typed commands,
  timeout, cancellation, output, retry, concurrency.
- [ADB lifecycle](adb-lifecycle.md) — locate, verify, version, server,
  diagnostics.
- [Device discovery](device-discovery.md) — parse, states, transport,
  debounce.
- [Device authorization](device-authorization.md) — authorization,
  wireless connect/disconnect, selected-device safety.
- [ADB command execution](adb-command-execution.md) — argument-safe
  invocation, timeout, cancellation, queue.
- [Device information](device-information.md) — properties, provenance,
  missing values.
- [Device Manager UI](device-manager-ui.md) — SwiftUI device management.
- [Database foundation](database-foundation.md) — SQLite init, migrations,
  integrity.
- [Database schema](database-schema.md) — required tables for local state.
- [Database indexing](database-indexing.md) — indexes, retention, maintenance.
- [Database import/export](database-import-export.md) — versioned backup/restore.
- [Application inventory](application-inventory.md) — package collection and parsing.
- [Application list UI](application-list-ui.md) — SwiftUI application browser.
- [Application operations](application-operations.md) — details, operations, safety.
- [APK library](apk-library.md) — local APK library and installer.
- [Debloat center](debloat-center.md) — package intelligence and debloat workflows.
- [Permissions and AppOps](permissions-appops.md) — permission management.
- [Process monitoring](process-monitoring.md) — processes and telemetry.
- [Network manager](network-manager.md) — connectivity and network policy.
- [File manager](file-manager.md) — file transfers.
- [Terminal and Logcat](terminal-logcat.md) — shell and logs.
- [Screen control](screen-control.md) — scrcpy and device utilities.
- [Automation engine](automation-engine.md) — workflows.
- [Android agent](android-agent.md) — companion agent.
- [Agent protocol](agent-protocol.md) — desktop/agent protocol.
- [Security and privacy](security-privacy.md) — security.
- [Testing and QA](testing-qa.md) — quality.
- [Release engineering](release-engineering.md) — release.
- [Product boundaries](product-boundaries.md) — platform support, scope,
  priorities, glossary.
- [Architecture decisions (ADRs)](decisions/) — recorded design decisions.
- [Contributing](../CONTRIBUTING.md)
- [Security policy](../SECURITY.md)
- [Changelog](../CHANGELOG.md)
