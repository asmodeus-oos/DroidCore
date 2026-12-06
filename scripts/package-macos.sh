#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/apps/macos"
swift build -c release

APP="/tmp/DroidCore.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp ".build/release/DroidCore" "$APP/Contents/MacOS/DroidCore"

for b in .build/release/*.bundle; do
  [ -e "$b" ] && cp -R "$b" "$APP/Contents/Resources/"
done

if [ -d "$ROOT/tools/platform-tools" ]; then
  cp -R "$ROOT/tools/platform-tools" "$APP/Contents/Resources/"
fi

cat > "$APP/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleExecutable</key><string>DroidCore</string>
<key>CFBundleIdentifier</key><string>com.droidcore.app</string>
<key>CFBundleName</key><string>DroidCore</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
</dict>
</plist>
EOF

echo "Packaged app at $APP"