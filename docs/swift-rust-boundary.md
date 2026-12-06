# Swift/Rust Boundary

## Bridge choice

UniFFI (see ADR-014). The bridge crate is `crates/droidcore-bridge`.

## Stable bridge API

- Only bridge types (`BridgeError`, `BridgeProgress`, `BridgeHandle`,
  `CancellationToken`) cross the boundary.
- Rust internal types never leak into Swift.

## Async operations

- Long-running Rust operations are exposed as async functions returning
  `BridgeResult<T>`. Swift calls them via generated async wrappers or a
  callback-based shim.

## Event delivery

- Rust pushes events to Swift through a registered event sink / callback
  registered at session start. Events are `BridgeProgress` and domain events.

## Cancellation

- Every long-running operation accepts a `CancellationToken`.
- Cancelling sets the token; Rust checks it cooperatively and returns
  `BridgeError::Cancelled`.

## Progress reporting

- Progress is reported via the event sink as `BridgeProgress` (fraction 0..1
  plus optional message). Final progress (1.0) is always delivered.

## Error conversion

- `DroidCoreError` converts to `BridgeError` via `From`. No internal detail
  leaks; messages are user-safe.

## Object lifetime and ownership

- Swift holds opaque handles (`BridgeHandle`); Rust owns the underlying state
  behind `Arc`. Handles are cheaply cloneable.

## Thread safety

- Bridge types are `Send + Sync` where shared. Rust side uses `Arc` and
  atomic flags. Swift calls may arrive on any thread; Rust must not assume a
  specific thread.

## Contract tests

- `crates/droidcore-bridge` tests verify error conversion, cancellation, and
  result conversion. No Rust internal type appears in the public bridge API.
