#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

APP_ID="pytemp-arduino-ui"
APP_NAME="pyTempArduino"
VERSION="${VERSION:-dev}"
BUILD_DIR="build-appimage"
APPDIR="$BUILD_DIR/AppDir"

command -v cargo >/dev/null || { echo "cargo is required" >&2; exit 1; }
command -v appimagetool >/dev/null || { echo "appimagetool is required" >&2; exit 1; }

rm -rf "$BUILD_DIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps"

cargo build --manifest-path rust-ui/Cargo.toml --release
install -m 0755 \
  rust-ui/target/release/pytemp-arduino-ui \
  "$APPDIR/usr/bin/$APP_ID"

cat > "$APPDIR/AppRun" <<EOF
#!/bin/sh
exec "\$(dirname "\$(readlink -f "\$0")")/usr/bin/$APP_ID" "\$@"
EOF
chmod 0755 "$APPDIR/AppRun"

cat > "$APPDIR/$APP_ID.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=$APP_NAME
Comment=Python Arduino fan controller
Exec=$APP_ID
Icon=$APP_ID
Categories=Utility;System;
Terminal=false
EOF

cp "$APPDIR/$APP_ID.desktop" \
  "$APPDIR/usr/share/applications/$APP_ID.desktop"

install -m 0644 "$APPDIR/$APP_ID.desktop" \
  "$APPDIR/$APP_ID.desktop"

install -m 0755 SensorList.py "$APPDIR/SensorList.py"
install -m 0755 \
  "Pyton_Code_no_Display(Made_with_AI_Help).py" \
  "$APPDIR/controller.py"

appimagetool --comp=xz -n "$APPDIR" \
  "$APP_NAME-$VERSION-x86_64.AppImage"
