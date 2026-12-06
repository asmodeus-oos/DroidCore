# Database Import/Export

Implemented in `crates/droidcore-persistence`.

## Format

- Versioned JSON bundle (`format_version`, currently 1).
- Includes `schema_version` for validation.
- Sections: settings, presets, package inventories, operation history, diagnostic reports.

## Export

- `export_bundle()` / `export_json()`.

## Import

- `import_json(json, &ImportOptions)`.
- Validates format version, schema version (rejects newer than current), size limits,
  collection sizes, and required fields.
- Imports settings, validated presets, package inventories, operation history, and
  diagnostic reports.
- Executable automation (workflows) is not imported automatically.

## Acceptance

- Restart preserves configuration and history via SQLite persistence.
- Migration/recovery paths tested.
- Import/export format is versioned.
