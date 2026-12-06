# Application Details and Operations (6.3-6.5)

Implemented in `crates/package-manager` and `apps/macos`.

## Details (6.3)

- Detail panel displays package metadata, permissions, components, signing (when
  available), catalog assessment, dependencies/warnings, and per-user install state.
- Available actions and reasons for unavailability are shown.

## Operations (6.4)

- Command builders for install (single/split/batch), disable, enable, uninstall,
  clear data/cache, force-stop, launch, extract APK.
- Verification helpers confirm final package state.
- Operation history and rollback guidance are represented in the UI flow.

## Safety (6.5)

- Target (device/user/package/action) shown before execution.
- Destructive operations require confirmation; batch destructive operations
  require stronger confirmation.
- Duplicate submissions prevented via operation guard.
- Partial batch failures reported per package.
- UI reports success only after verification.
