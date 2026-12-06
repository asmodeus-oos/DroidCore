# Command Execution Contract

Defined in `crates/droidcore-core` (`command` module). Shared by Swift, Rust,
and Kotlin.

## CommandRequest

- `id`: `OperationId`.
- `target`: `CommandTarget { device_id, user_id }`.
- `program`: single executable name (no spaces).
- `args`: argument array. Never a shell string.
- `timeout_ms`: operation timeout (> 0).
- `cancellation`: `CancellationToken`.
- `confirmation`: `Confirmation { required, prompt, risk }`.
- `retry`: `RetryPolicy { max_attempts, backoff_ms, condition }`.
- `idempotent`: bool.
- `provenance`: `Provenance`.

## Output

`CommandOutput { stdout, stderr, exit_code, duration_ms }` with `success()`.

## Retry policy

- `RetryCondition`: never, on_transient_failure, on_timeout, always.
- Default: 1 attempt, no retry.

## Concurrency

- `ConcurrencyPolicy { max_per_device }` (default 4).
- Enforced per device by the task engine.

## Confirmation

- Commands requiring confirmation set `confirmation.required = true` with a
  prompt and risk level. UI must confirm before execution.

## Shell safety

- Prohibit shell-string interpolation for untrusted package names and paths.
- Use process argument arrays (`adb_args` helper) for ADB invocation.
- `CommandRequest::validate()` rejects empty/multi-token programs and zero
  timeout.

## Idempotency

- `idempotent` indicates safe retry without side effects. Non-idempotent
  operations require confirmation and are not auto-retried.

## Provenance

- Every command carries `Provenance` for audit and redaction.
