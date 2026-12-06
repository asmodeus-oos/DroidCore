#!/usr/bin/env bash
# Verify an ADB binary against the pinned checksum.
# Usage: scripts/verify-adb.sh <path-to-adb>
set -euo pipefail

ADB_PATH="${1:-}"
if [[ -z "$ADB_PATH" || ! -x "$ADB_PATH" ]]; then
  echo "Usage: $0 <path-to-adb>" >&2
  exit 2
fi

# Pinned platform-tools version and expected SHA-256.
# Update these together with docs/dependency-management.md.
PINNED_VERSION="35.0.2"
EXPECTED_SHA256="<fill-with-actual-sha256>"

ACTUAL_SHA256="$(shasum -a 256 "$ADB_PATH" | awk '{print $1}')"
echo "ADB: $ADB_PATH"
echo "Pinned version: $PINNED_VERSION"
echo "Expected SHA-256: $EXPECTED_SHA256"
echo "Actual   SHA-256: $ACTUAL_SHA256"

if [[ "$EXPECTED_SHA256" == "<fill-with-actual-sha256>" ]]; then
  echo "ERROR: pinned checksum not populated. Update scripts/verify-adb.sh and docs/dependency-management.md." >&2
  exit 3
fi

if [[ "$ACTUAL_SHA256" != "$EXPECTED_SHA256" ]]; then
  echo "ERROR: ADB checksum mismatch. Refusing to use this binary." >&2
  exit 1
fi

echo "OK: ADB checksum verified."
