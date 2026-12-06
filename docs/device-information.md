# Device Information

Implemented in `crates/adb-engine` (`device_info` module).

## Collected fields

- Manufacturer, model, product, device codename.
- Android release, SDK level, build fingerprint, security patch.
- CPU ABI and architecture.
- Display size and density.
- Storage, memory, battery.

## Provenance

- Every field records `FieldProvenance { source, collected_at_ms }`.

## Missing/restricted properties

- Missing or restricted values remain `None`; collection continues.
- All commands use argument arrays (no shell interpolation).

## Exit criteria

- DroidCore discovers, connects, identifies, and executes commands against
  multiple devices.
- Device-scoped queues prevent commands targeting the wrong device.
