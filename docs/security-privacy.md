# Security and Privacy (20)

## macOS

- Secrets stored via Keychain (`KeychainHelper`).
- Least-privilege filesystem access; no whole-app root.
- Signed/hardened runtime and minimal entitlements planned for release.
- Dependency hash verification and log redaction.

## Android

- Agent keys in Android Keystore (`KeystoreHelper`).
- Minimum permissions with explanations; no unnecessary Accessibility/VPN.
- Authenticated remote commands with capability authorization and revocation.

## Threat modeling

- Malicious USB/ADB endpoints, compromised networks, stolen sessions, malformed APK/presets/workflows, protocol downgrade/replay, unauthorized root. Mitigations and tests tracked in QA.
