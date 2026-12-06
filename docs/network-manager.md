# Network Manager (11)

Implemented in `crates/network-manager` and `apps/macos` (`Features/Network`).

## Capabilities

- Connectivity state detection.
- Wi-Fi/VPN state display where permitted.
- App network permission inspection.
- Firewall provider interface and capability detection.
- Optional VPN/Shizuku/root adapters with explicit consent.
- Active mechanism and limitations display.
- Per-app policy list, preview, apply, verify.
- Emergency disable/recover connectivity.
- Logging of policy changes.

## Acceptance

- Network controls not advertised without valid enforcement mechanism.
- User can identify active mechanism.
- User can disable and recover connectivity.
