# Device Authorization and Connection

Implemented in `crates/adb-engine` (`connection` module).

## Authorization

- `AuthorizationState`: Authorized, Unauthorized, Offline, Unknown.
- `explain()` provides user-facing guidance, including accepting the RSA key
  fingerprint dialog.
- Authorization changes are detected via device discovery polling.

## Wireless

- `WirelessEndpoint { host, port }` with `serial()` formatting.
- `wireless_connect` runs `adb connect` with timeout handling.
- `wireless_disconnect` runs `adb disconnect` for one selected device.
- `reconnect` disconnects then connects for transient interruptions.
- `handle_stale_endpoint` returns the endpoint for retry.

## Selected device safety

- `SelectedDevice::ensure_matches` prevents commands from being sent to the
  wrong selected device.

## Tests

- Authorization explanations, endpoint formatting, selected-device guard,
  multi-device independence.
