# Device Discovery

Implemented in `crates/adb-engine` (`discovery` module).

## Parsing

- `parse_devices_output` parses `adb devices -l`.
- Identifies serial, state (device/offline/unauthorized/unknown), and
  key:value metadata (model, device, product, transport_id).
- Detects emulator devices (serial starts with `emulator-`) and Wi-Fi
  devices (serial contains `:` or `.`).
- Skips daemon messages and blank lines; handles unexpected characters by
  trimming and ignoring malformed tokens.

## Inventory

- `DeviceInventory` holds the current device list.
- `refresh_if_due` debounces repeated discovery events.
- `force_refresh` bypasses debounce for explicit user refresh.

## Subscription

- Callers poll or subscribe to refresh events; debounce prevents storms
  during hot-plug/unplug.

## Tests

- Parsing sample output, empty output, daemon lines, debounce behavior.
