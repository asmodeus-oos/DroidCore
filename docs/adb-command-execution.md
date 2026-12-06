# ADB Command Execution

Implemented in `crates/adb-engine` (`executor` module).

## Invocation

- Argument arrays only; no shell-string interpolation.
- Captures stdout, stderr, exit status, and duration.

## Timeout and cancellation

- Per-command timeout via `timeout_ms`.
- Cancellation token support; kills the process on cancel/timeout.

## Output

- Size limits with truncation marker.
- Streaming helper emits captured output in chunks.

## Queue and concurrency

- `DeviceCommandQueue` serializes commands per device.
- Independent devices run concurrently.

## Tracing and redaction

- Structured tracing spans per execution.
- Sensitive values redacted in logs.

## Tests

- Malformed input, echo capture, stderr/failure, timeout, cancellation,
  truncation, device queue independence.
