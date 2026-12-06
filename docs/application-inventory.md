# Application Inventory Collection (6.1)

Implemented in `crates/package-manager`.

## Capabilities

- Parse `pm list packages` output (with/without APK paths).
- Parse `dumpsys package` output best-effort (version, SDK, UID, enabled, paths,
  permissions, components).
- Support selected Android user via command builders.
- Distinguish system/user packages (`system` field).
- Read version name/code, enabled state, installer (where available), target SDK,
  UID, APK paths, and declared components.
- Partial results parsed safely; missing fields remain `None`/empty.
- Inventory includes device ID, user ID, timestamp, source.
- `diff_inventory` compares current vs prior scan (added/removed/changed).

## Notes

- Size metrics (package/data/cache) are not always available via ADB; use
  `parse_du_output` for best-effort measurements.
