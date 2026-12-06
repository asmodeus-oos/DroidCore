# Process Manager and Monitoring (10)

Implemented in `crates/process-manager` and `apps/macos`.

## Process inspection (10.1)

- Parse process list (PID, UID, package association, command).
- Search, sort by memory, filter by package.
- Bounded refresh; force-stop only for app processes.

## Telemetry (10.2)

- Battery, charging, temperature, health.
- Memory and storage info.
- CPU/network labeled unavailable where not exposed.

## Dashboard (10.3)

- Overview cards, storage/memory/battery visualizations, connection status.
- Recent operations and warnings.
- Refresh and stale-data indicators; accessible chart alternatives.
