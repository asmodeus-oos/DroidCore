# Shared Domain Types

Defined in `crates/droidcore-core`. All crates reuse these instead of
redefining them.

## Identifiers

- `DeviceId`, `PackageId`, `TaskId`, `OperationId`, `AgentSessionId`, `UserId`.
- Newtype wrappers around `String`; serializable, comparable, hashable.

## Enums

- `ConnectionState`: disconnected, connecting, connected, reconnecting, error.
- `Transport`: usb, adb_wifi, agent.
- `AccessMode`: standard, adb, shizuku, root.
- `OperationStatus`: pending, running, succeeded, failed, cancelled, rolled_back.
- `Reversibility`: reversible, irreversible, unknown.

## Capability model

- `Capability` enum (shell, root, shizuku, file_manager, ...).
- `Capabilities` struct holding a `BTreeSet<Capability>`.

## Error taxonomy

- `DroidCoreError` with variants: transport, device_not_found, permission_denied,
  capability_missing, invalid_argument, timeout, cancelled, io, parse, unknown.
- `Result<T>` alias.

## Provenance

- `ObservationSource` (adb, agent, shizuku, root, manual, cached).
- `Provenance` struct with source, collected_at_ms, device_id, agent_session.

## Time

- `TimestampMs` = milliseconds since Unix epoch (UTC).
- `TimeZoneName` = IANA name or "UTC".
- `utc_now_ms()` helper.

## Redaction

- `redact_secret`, `redact_serial`, `redact_email` for logs and UI.
