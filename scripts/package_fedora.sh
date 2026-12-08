#!/usr/bin/env bash
# ==============================================================================
# AR Odia Input Tool - Fedora RPM & Installer Packager
# Desktop Application + IBus System-Wide Input Method
# ==============================================================================
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DIST_DIR="$PROJECT_ROOT/dist"

mkdir -p "$DIST_DIR"

echo "=== Building Fedora RPM & Installer for AR Odia Input Tool ==="

# 1. Check binaries and data
cd "$PROJECT_ROOT"
BIN_APP="$PROJECT_ROOT/target/release/odia-desktop"
BIN_CLI="$PROJECT_ROOT/target/release/odia-cli"
LIB_IBUS="$PROJECT_ROOT/target/release/libodia_engine.so"
DAEMON_IBUS="$PROJECT_ROOT/crates/odia-ibus/daemon/ibus-engine-ar-odia"
XML_IBUS="$PROJECT_ROOT/crates/odia-ibus/component/ar-odia.xml"
BUNDLE_FILE="$PROJECT_ROOT/data/odia_bundle.bin"

if [ ! -f "$BUNDLE_FILE" ]; then
    echo "[!] Error: Linguistic bundle data/odia_bundle.bin is missing!"
    exit 1
fi

# Build with cargo if cargo is present
if which cargo >/dev/null 2>&1; then
    if [ ! -f "$BIN_APP" ] || [ ! -f "$LIB_IBUS" ]; then
        echo "[*] Compiling Linux release binaries & IBus library with Cargo..."
        cargo build --release -p odia-desktop -p odia-cli -p odia-ibus
    fi
else
    echo "[!] Notice: 'cargo' not found in PATH."
    if [ ! -f "$BIN_APP" ] || [ ! -f "$LIB_IBUS" ]; then
        echo "[!] Cannot proceed without compiled Linux binaries."
        echo "    Please run 'bash scripts/setup_fedora.sh' to install cargo, rust & dependencies,"
        echo "    then re-run this packaging script."
        exit 1
    fi
fi

# 2. Build RPM package using rpmbuild
if which rpmbuild >/dev/null 2>&1; then
    echo "--- Building Fedora RPM (.rpm) ---"
    RPM_TOPDIR="/tmp/ar-odia-rpmbuild"
    rm -rf "$RPM_TOPDIR"
    mkdir -p "$RPM_TOPDIR"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}

    # Copy files needed by binary spec into SOURCES
    cp "$BIN_APP" "$RPM_TOPDIR/SOURCES/odia-desktop"
    if [ -f "$BIN_CLI" ]; then
        cp "$BIN_CLI" "$RPM_TOPDIR/SOURCES/odia-cli"
    else
        touch "$RPM_TOPDIR/SOURCES/odia-cli"
        chmod 755 "$RPM_TOPDIR/SOURCES/odia-cli"
    fi
    cp "$LIB_IBUS" "$RPM_TOPDIR/SOURCES/libodia_engine.so"
    cp "$DAEMON_IBUS" "$RPM_TOPDIR/SOURCES/ibus-engine-ar-odia"
    cp "$XML_IBUS" "$RPM_TOPDIR/SOURCES/ar-odia.xml"
    cp "$BUNDLE_FILE" "$RPM_TOPDIR/SOURCES/odia_bundle.bin"
    cp "$PROJECT_ROOT/packaging/ar-odia.desktop" "$RPM_TOPDIR/SOURCES/ar-odia.desktop"
    cp "$PROJECT_ROOT/packaging/ar-odia.svg" "$RPM_TOPDIR/SOURCES/ar-odia.svg"
    cp "$PROJECT_ROOT/packaging/rpm/ar-odia-bin.spec" "$RPM_TOPDIR/SPECS/ar-odia.spec"

    rpmbuild --define "_topdir $RPM_TOPDIR" --define "_tmppath /tmp" -bb "$RPM_TOPDIR/SPECS/ar-odia.spec"

    # Find and copy resulting RPM to dist/
    RPM_FILE=$(find "$RPM_TOPDIR/RPMS" -name "*.rpm" | head -n 1)
    if [ -n "$RPM_FILE" ] && [ -f "$RPM_FILE" ]; then
        cp "$RPM_FILE" "$DIST_DIR/"
        echo "[✓] Successfully created Fedora RPM: $DIST_DIR/$(basename "$RPM_FILE")"
    else
        echo "[!] Warning: RPM file not found after rpmbuild."
    fi
else
    echo "[!] 'rpmbuild' not found. Skipping RPM generation. Run 'sudo dnf install -y rpm-build' to enable."
fi

# 3. Create Standalone Portable Fedora Installer Bundle (.tar.gz)
TAR_NAME="ar-odia-1.0.0-fedora-x86_64.tar.gz"
echo "--- Creating Standalone Fedora Installer Tarball ---"
TAR_TMP="/tmp/ar-odia-fedora-bundle"
rm -rf "$TAR_TMP"
mkdir -p "$TAR_TMP/bin" "$TAR_TMP/lib" "$TAR_TMP/data" "$TAR_TMP/packaging" "$TAR_TMP/ibus"

cp "$BIN_APP" "$TAR_TMP/bin/ar-odia-app"
if [ -f "$BIN_CLI" ]; then
    cp "$BIN_CLI" "$TAR_TMP/bin/odia-cli"
fi
cp "$LIB_IBUS" "$TAR_TMP/lib/libodia_engine.so"
cp "$DAEMON_IBUS" "$TAR_TMP/ibus/ibus-engine-ar-odia"
cp "$XML_IBUS" "$TAR_TMP/ibus/ar-odia.xml"
cp "$BUNDLE_FILE" "$TAR_TMP/data/odia_bundle.bin"
cp "$PROJECT_ROOT/packaging/ar-odia.desktop" "$TAR_TMP/packaging/ar-odia.desktop"
cp "$PROJECT_ROOT/packaging/ar-odia.svg" "$TAR_TMP/packaging/ar-odia.svg"
cp "$PROJECT_ROOT/scripts/install_fedora.sh" "$TAR_TMP/install.sh"
cp "$PROJECT_ROOT/scripts/uninstall_fedora.sh" "$TAR_TMP/uninstall.sh"
cp "$PROJECT_ROOT/scripts/register_ibus.sh" "$TAR_TMP/register_ibus.sh"
cp "$PROJECT_ROOT/scripts/unregister_ibus.sh" "$TAR_TMP/unregister_ibus.sh"
chmod +x "$TAR_TMP/install.sh" "$TAR_TMP/uninstall.sh" "$TAR_TMP/register_ibus.sh" "$TAR_TMP/unregister_ibus.sh"

cat << 'EOF' > "$TAR_TMP/README.txt"
AR Odia Input Tool - Fedora Linux Portable Release
===================================================

Features:
  1. Standalone Desktop GUI Application (ar-odia-app)
  2. System-Wide Phonetic Typing IME via IBus (Type in Chrome, Word, etc.)
  3. CLI Transliteration & Benchmarking Tool (odia-cli)

Installation:
  Open a terminal inside this directory and run:
    sudo ./install.sh

Using System-Wide Typing (Chrome, LibreOffice, Firefox, VS Code, etc.):
  1. Press Super + Space to switch to 'ଓ Odia (AR Phonetic)'
  2. Type English phonetically: e.g. 'namaskar' -> instant Odia suggestion popup
  3. Press Space or 1-9 to accept candidates
  4. Press Super + Space to return to English

Uninstallation:
  sudo ./uninstall.sh
EOF

tar -czf "$DIST_DIR/$TAR_NAME" -C "$TAR_TMP" .
echo "[✓] Created standalone installer tarball: $DIST_DIR/$TAR_NAME"

echo "====================================================="
echo "  Fedora Packaging Completed!"
echo "  Generated files in $DIST_DIR:"
ls -lh "$DIST_DIR"
echo "====================================================="
