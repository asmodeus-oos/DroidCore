# Database Indexing and Retention

Implemented in `crates/droidcore-persistence` (migration `migrations/0003_indexing_retention.sql`).

## Indexes

- Device identifiers: `devices(serial)`, `device_observations(device_id)`.
- Package name and device ID: `applications(device_id)`, `applications(device_id, package_name)`,
  `applications(package_name)`, `package_evidence(package_name)`.
- Operation timestamps: `operations(started_at_ms)`, `operations(device_id, started_at_ms)`.
- Task status: `tasks(status)`, `tasks(scheduled_at_ms)`.
- Workflow run status: `workflow_runs(workflow_id)`, `workflow_runs(status)`, `workflow_runs(device_id)`.

## Retention

- `RetentionSettings { history_days, log_days }` with defaults 90/30 days.
- Stored in `settings` under `retention.history_days` / `retention.log_days`.
- Access via `retention_settings()` / `set_retention_settings()`.

## Maintenance

- `vacuum()`, `wal_checkpoint()`, `maintenance()` (checkpoint + ANALYZE + VACUUM).

## Large logs

- Diagnostic reports store a file path (`path`) rather than inlining large log
  content; use `record_diagnostic_report(..., log_path)`.

## Performance

- Tested with 5,000 devices and 50,000 applications; indexed lookup under 1s.
