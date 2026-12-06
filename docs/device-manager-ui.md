# Device Manager UI

Implemented in `apps/macos` (`Features/Devices`).

## Features

- Devices navigation destination with split view.
- Device list grouped and searchable.
- Device detail view with info, actions, metadata.
- USB/Wi-Fi/Agent connection indicators and state badges.
- Manual and automatic refresh.
- Connect/disconnect/reconnect actions.
- Wireless pairing flow with QR and pairing-code entry.
- Device aliases, groups, favorites.
- Device info export, diagnostics entry.
- Empty, unauthorized, offline, error states.
- Accessibility labels and keyboard navigation.

## Acceptance

- Every connected device and its authorization state is identifiable.
- Switching devices updates device-scoped views safely.
- Disconnection reflected without restart.
