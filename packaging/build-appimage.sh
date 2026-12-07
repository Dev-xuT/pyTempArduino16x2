#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

APP_ID="pytemp-arduino-ui"
APP_NAME="pyTempArduino"
VERSION="${VERSION:-dev}"
BUILD_DIR="${BUILD_DIR:-build-appimage}"
APPDIR="$BUILD_DIR/AppDir"

PYTHON_RUNTIME_DIR="${PYTHON_RUNTIME_DIR:?Set PYTHON_RUNTIME_DIR}"
PYTHON_BIN="${PYTHON_BIN:?Set PYTHON_BIN}"
PYTHON_SITE_PACKAGES="${PYTHON_SITE_PACKAGES:?Set PYTHON_SITE_PACKAGES}"
APPIMAGETOOL="${APPIMAGETOOL:-appimagetool}"

command -v cargo >/dev/null
command -v "$APPIMAGETOOL" >/dev/null
test -x "$PYTHON_BIN"
test -d "$PYTHON_RUNTIME_DIR/lib"
test -d "$PYTHON_SITE_PACKAGES"
test -f ASicon.png

PYTHON_VERSION="$(
    "$PYTHON_BIN" -c \
    'import sys; print(f"{sys.version_info.major}.{sys.version_info.minor}")'
)"

PYTHON_LIB="$PYTHON_RUNTIME_DIR/lib/python$PYTHON_VERSION"
test -d "$PYTHON_LIB"

PYTHONPATH="$PYTHON_SITE_PACKAGES" \
    "$PYTHON_BIN" -c 'import psutil, serial'

rm -rf "$BUILD_DIR"

mkdir -p \
    "$APPDIR/usr/bin" \
    "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
    "$APPDIR/opt/python" \
    "$APPDIR/opt/app"

cargo build \
    --manifest-path rust-ui/Cargo.toml \
    --release

install -m 0755 \
    rust-ui/target/release/pytemp-arduino-ui \
    "$APPDIR/usr/bin/$APP_ID"

cp -a "$PYTHON_RUNTIME_DIR/." "$APPDIR/opt/python/"

mkdir -p \
    "$APPDIR/opt/python/lib/python$PYTHON_VERSION/site-packages"

cp -a \
    "$PYTHON_SITE_PACKAGES/." \
    "$APPDIR/opt/python/lib/python$PYTHON_VERSION/site-packages/"

ln -sfn \
    "python$PYTHON_VERSION" \
    "$APPDIR/opt/python/bin/python3"

install -m 0644 \
    SensorList.py \
    "$APPDIR/opt/app/SensorList.py"

install -m 0644 \
    "Pyton_Code_no_Display(Made_with_AI_Help).py" \
    "$APPDIR/opt/app/Pyton_Code_no_Display(Made_with_AI_Help).py"

install -m 0644 ASicon.png "$APPDIR/ASicon.png"
install -m 0644 ASicon.png \
    "$APPDIR/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
install -m 0644 ASicon.png "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
set -eu

APPDIR="$(dirname "$(readlink -f "$0")")"
PYTHON_DIR="$APPDIR/opt/python"

PYTHON_VERSION="$(
    find "$PYTHON_DIR/lib" \
        -maxdepth 1 \
        -type d \
        -name 'python3.*' \
        -printf '%f\n' |
        sort -V |
        tail -n 1
)"

test -n "$PYTHON_VERSION"

export PYTEMP_APPDIR="$APPDIR"
export PYTEMP_PYTHON="$PYTHON_DIR/bin/python3"
export PYTEMP_SENSOR_LIST="$APPDIR/opt/app/SensorList.py"
export PYTEMP_CONTROLLER="$APPDIR/opt/app/Pyton_Code_no_Display(Made_with_AI_Help).py"

export PYTHONHOME="$PYTHON_DIR"
export PYTHONPATH="$PYTHON_DIR/lib/$PYTHON_VERSION/site-packages"
export LD_LIBRARY_PATH="$PYTHON_DIR/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

exec "$APPDIR/usr/bin/pytemp-arduino-ui" "$@"
EOF

chmod 0755 "$APPDIR/AppRun"

cat > "$APPDIR/$APP_ID.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=$APP_NAME
Comment=CPU/GPU temperature and Arduino fan controller
Exec=$APP_ID
Icon=ASicon
Categories=Utility;System;
Terminal=false
EOF

cp \
    "$APPDIR/$APP_ID.desktop" \
    "$APPDIR/usr/share/applications/$APP_ID.desktop"

ARCH=x86_64 \
"$APPIMAGETOOL" \
    --comp=xz \
    -n \
    "$APPDIR" \
    "$APP_NAME-$VERSION-x86_64.AppImage"
