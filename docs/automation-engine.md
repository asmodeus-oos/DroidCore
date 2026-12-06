# Automation Engine (15)

Implemented in `crates/automation-engine` and `apps/macos` (`Features/Automation`).

## Workflow engine

- Versioned JSON workflow schema with step types (action, condition, wait, parallel, approval).
- Input/output variables, condition syntax, timeouts, retries, stop-on-failure, approval actions.
- Parser, schema validation, dry-run, sequential/conditional/parallel execution, cancellation.
- Progress reporting, run history, import/export, built-in templates.
- Untrusted workflows require explicit approval before execution.

## Acceptance

- Partial failure/recovery testable; untrusted import not auto-executed.
