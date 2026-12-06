# Permissions and AppOps (9)

Implemented in `crates/permission-engine` and `apps/macos` (`Features/Permissions`).

## Capabilities

- Enumerate declared/granted/denied/special permissions from dumpsys.
- Group by protection level; display descriptions.
- Grant/revoke runtime permissions where supported.
- Inspect/modify supported AppOps.
- Identify special permissions requiring user action and link to settings.
- Support selected Android user.
- Single-app permission view; batch operations with preview and verification.
- Unsupported operations explained and not shown as available.

## Acceptance

- UI distinguishes declared/granted/denied/special.
- Unsupported operations not available.
- Permission changes verified after execution.
