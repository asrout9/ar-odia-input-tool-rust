#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DIST_DIR="$RUST_ROOT/dist"

mkdir -p "$DIST_DIR"

echo "=== Packaging AR Odia Input Tool for Linux ==="

# Build release binaries if cargo is available
cd "$RUST_ROOT"
if which cargo >/dev/null 2>&1; then
    echo "--- Compiling release binaries with Cargo ---"
    cargo build --release -p odia-desktop
    cargo build --release -p odia-cli
fi

BIN_PATH="$RUST_ROOT/target/release/odia-desktop"
CLI_PATH="$RUST_ROOT/target/release/odia-cli"
BUNDLE_PATH="$RUST_ROOT/data/odia_bundle.bin"

if [ ! -f "$BUNDLE_PATH" ]; then
    echo "[!] Error: Linguistic bundle not found at $BUNDLE_PATH"
    exit 1
fi

# 1. Build Debian (.deb) package
if which dpkg-deb >/dev/null 2>&1 && [ -f "$BIN_PATH" ]; then
    echo "--- Building Debian Package (.deb) ---"
    PKG_NAME="ar-odia-input-tool_1.0.0_amd64"
    PKG_DIR="/tmp/$PKG_NAME"
    rm -rf "$PKG_DIR"

    mkdir -p "$PKG_DIR/DEBIAN"
    mkdir -p "$PKG_DIR/usr/bin"
    mkdir -p "$PKG_DIR/usr/share/ar-odia"
    mkdir -p "$PKG_DIR/usr/share/applications"
    mkdir -p "$PKG_DIR/usr/share/icons/hicolor/scalable/apps"

    cp "$RUST_ROOT/packaging/debian/control" "$PKG_DIR/DEBIAN/"
    cp "$RUST_ROOT/packaging/debian/postinst" "$PKG_DIR/DEBIAN/"
    cp "$RUST_ROOT/packaging/debian/postrm" "$PKG_DIR/DEBIAN/"
    chmod 755 "$PKG_DIR/DEBIAN/postinst" "$PKG_DIR/DEBIAN/postrm"

    cp "$BIN_PATH" "$PKG_DIR/usr/bin/ar-odia-app"
    chmod 755 "$PKG_DIR/usr/bin/ar-odia-app"
    if [ -f "$CLI_PATH" ]; then
        cp "$CLI_PATH" "$PKG_DIR/usr/bin/odia-cli"
        chmod 755 "$PKG_DIR/usr/bin/odia-cli"
    fi

    cp "$BUNDLE_PATH" "$PKG_DIR/usr/share/ar-odia/odia_bundle.bin"
    cp "$RUST_ROOT/packaging/ar-odia.desktop" "$PKG_DIR/usr/share/applications/"
    cp "$RUST_ROOT/packaging/ar-odia.svg" "$PKG_DIR/usr/share/icons/hicolor/scalable/apps/"

    dpkg-deb --build "$PKG_DIR" "$DIST_DIR/${PKG_NAME}.deb"
    echo "[OK] Created $DIST_DIR/${PKG_NAME}.deb"
else
    echo "[!] dpkg-deb not found or binary missing. Skipping .deb packaging."
fi

# 2. Build Fedora RPM (.rpm) package
if which rpmbuild >/dev/null 2>&1; then
    bash "$SCRIPT_DIR/package_fedora.sh"
fi

# 3. Universal Portable Tarball
TAR_NAME="ar-odia-input-tool-linux-x86_64-v1.0.0.tar.gz"
echo "--- Creating Portable Universal Tarball ---"
TAR_TMP="/tmp/ar-odia-tar"
rm -rf "$TAR_TMP"
mkdir -p "$TAR_TMP/bin" "$TAR_TMP/data"
if [ -f "$BIN_PATH" ]; then
    cp "$BIN_PATH" "$TAR_TMP/bin/ar-odia-app"
fi
if [ -f "$CLI_PATH" ]; then
    cp "$CLI_PATH" "$TAR_TMP/bin/odia-cli"
fi
cp "$BUNDLE_PATH" "$TAR_TMP/data/odia_bundle.bin"
cp "$RUST_ROOT/packaging/ar-odia.desktop" "$TAR_TMP/"
cp "$RUST_ROOT/packaging/ar-odia.svg" "$TAR_TMP/"
cp "$RUST_ROOT/scripts/install_fedora.sh" "$TAR_TMP/install.sh"
cp "$RUST_ROOT/scripts/uninstall_fedora.sh" "$TAR_TMP/uninstall.sh"

tar -czf "$DIST_DIR/$TAR_NAME" -C "$TAR_TMP" .
echo "[OK] Created portable tarball: $DIST_DIR/$TAR_NAME"

echo "=== Linux Packaging Completed! ==="
