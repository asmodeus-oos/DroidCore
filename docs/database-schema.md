# Database Schema (Required Tables)

Implemented in `crates/droidcore-persistence` (migration `migrations/0002_required_tables.sql`).

## Tables

- `devices` — connected Android devices and their current state.
- `device_observations` — timestamped observations collected from a device.
- `applications` — installed applications per device/user.
- `application_components` — components (activities/services/receivers/providers) per application.
- `application_permissions` — permission grants per application.
- `package_profiles` — known package metadata/catalog.
- `package_evidence` — evidence supporting package recommendations.
- `operations` — device/file operations with status and reversibility.
- `tasks` — scheduled/running tasks.
- `presets` — reusable operation presets.
- `preset_items` — items contained in a preset.
- `agent_sessions` — desktop-agent sessions per device.
- `agent_capabilities` — capabilities granted in a session.
- `workflows` — workflow definitions.
- `workflow_runs` — executions of a workflow.
- `file_transfers` — file push/pull transfer records.
- `apk_library_items` — local APK library entries.
- `diagnostic_reports` — generated diagnostic reports.
- `settings` — key/value application settings.
- `schema_migrations` — migration tracking.

## Notes

- All tables use `CREATE TABLE IF NOT EXISTS` and are created on database open.
- Foreign keys reference `devices`, `applications`, `package_profiles`, `presets`,
  `agent_sessions`, and `workflows` with `ON DELETE CASCADE`/`SET NULL`.
- Migration version 2 records these tables in `schema_version`/`schema_migrations`.
