# Agent Protocol and Compatibility (17)

Implemented in `crates/agent-protocol`, `protocols/proto/droidcore.proto`, and Android `data/Protocol.kt`.

## Protocol

- Protocol version 1; capability/device info/agent status/app inventory/operation request/result/file transfer/telemetry/event/error messages.
- Rust and Kotlin message definitions; JSON encode/decode with size limits and version checks.
- Unknown-field handling, timeouts, cancellation, idempotency keys.
- Backward/forward compatibility policy: same major version required; mismatched versions rejected.

## Tests

- Protocol serialization, version mismatch, size limits, unknown fields.
