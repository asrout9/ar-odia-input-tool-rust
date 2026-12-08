#!/usr/bin/env bash
# ==============================================================================
# AR Odia Input Tool - Fedora Linux System Installer
# Desktop Application + IBus System-Wide Input Method
# ==============================================================================
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
NC='\033[0m' # No Color

echo -e "${BLUE}${BOLD}======================================================${NC}"
echo -e "${BLUE}${BOLD}   AR Odia Input Tool (ଓଡ଼ିଆ ଇନପୁଟ ଟୁଲ) - Fedora Installer ${NC}"
echo -e "${BLUE}${BOLD}======================================================${NC}"

# 1. Verify OS
if [ -f /etc/os-release ]; then
    . /etc/os-release
    if [[ "$ID" != "fedora" && "$ID_LIKE" != *"fedora"* && "$ID_LIKE" != *"rhel"* ]]; then
        echo -e "${YELLOW}[!] Notice: This installer is tailored for Fedora / RHEL systems.${NC}"
        echo -e "${YELLOW}    Current OS detected: ${PRETTY_NAME:-$ID}${NC}"
    else
        echo -e "${GREEN}[✓] Detected Fedora system: ${PRETTY_NAME}${NC}"
    fi
fi

# 2. Require root permissions for system-wide installation
if [ "$EUID" -ne 0 ]; then
    echo -e "${YELLOW}[*] Administrative permissions are required to install system-wide.${NC}"
    echo -e "${YELLOW}[*] Elevating with sudo...${NC}"
    exec sudo bash "$0" "$@"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

# Helper function to check if a binary is a valid Linux ELF executable
is_linux_elf() {
    local bin="$1"
    if [ -f "$bin" ]; then
        if file "$bin" 2>/dev/null | grep -q "ELF"; then
            return 0
        fi
    fi
    return 1
}

# 3. Detect existing binaries
APP_BIN=""
CLI_BIN=""

if is_linux_elf "$SCRIPT_DIR/bin/ar-odia-app"; then
    APP_BIN="$SCRIPT_DIR/bin/ar-odia-app"
elif is_linux_elf "$ROOT_DIR/bin/ar-odia-app"; then
    APP_BIN="$ROOT_DIR/bin/ar-odia-app"
elif is_linux_elf "$ROOT_DIR/target/release/odia-desktop"; then
    APP_BIN="$ROOT_DIR/target/release/odia-desktop"
fi

if is_linux_elf "$SCRIPT_DIR/bin/odia-cli"; then
    CLI_BIN="$SCRIPT_DIR/bin/odia-cli"
elif is_linux_elf "$ROOT_DIR/bin/odia-cli"; then
    CLI_BIN="$ROOT_DIR/bin/odia-cli"
elif is_linux_elf "$ROOT_DIR/target/release/odia-cli"; then
    CLI_BIN="$ROOT_DIR/target/release/odia-cli"
fi

# 4. Check & Install Dependencies via DNF
if which dnf >/dev/null 2>&1; then
    REQUIRED_PKGS=("webkit2gtk4.1" "gtk3" "google-noto-sans-oriya-fonts" "ibus" "desktop-file-utils" "python3-gobject")
    
    # If Linux binary or IBus engine library is missing, we need the build toolchain
    if [ -z "$APP_BIN" ] || [ ! -f "$ROOT_DIR/target/release/libodia_engine.so" ]; then
        REQUIRED_PKGS+=("cargo" "rust" "gcc" "gcc-c++" "make" "webkit2gtk4.1-devel" "gtk3-devel" "openssl-devel" "ibus-devel" "rpm-build")
    fi

    MISSING_PKGS=()
    for pkg in "${REQUIRED_PKGS[@]}"; do
        if ! rpm -q "$pkg" >/dev/null 2>&1; then
            MISSING_PKGS+=("$pkg")
        fi
    done

    if [ ${#MISSING_PKGS[@]} -gt 0 ]; then
        echo -e "${BLUE}[*] Installing required Fedora packages via dnf: ${MISSING_PKGS[*]}...${NC}"
        dnf install -y "${MISSING_PKGS[@]}"
    else
        echo -e "${GREEN}[✓] All necessary Fedora packages are installed.${NC}"
    fi
fi

# 5. Build application if binaries are not present
cd "$ROOT_DIR"
if [ -z "$APP_BIN" ]; then
    echo -e "${BLUE}[*] Compiling native Linux release binaries with Cargo...${NC}"
    if [ -n "$SUDO_USER" ] && [ "$SUDO_USER" != "root" ]; then
        sudo -u "$SUDO_USER" cargo build --release -p odia-desktop -p odia-cli -p odia-ibus
    else
        cargo build --release -p odia-desktop -p odia-cli -p odia-ibus
    fi

    if is_linux_elf "$ROOT_DIR/target/release/odia-desktop"; then
        APP_BIN="$ROOT_DIR/target/release/odia-desktop"
    fi
    if is_linux_elf "$ROOT_DIR/target/release/odia-cli"; then
        CLI_BIN="$ROOT_DIR/target/release/odia-cli"
    fi
fi

# Ensure IBus engine library is compiled
if [ ! -f "$ROOT_DIR/target/release/libodia_engine.so" ]; then
    echo -e "${BLUE}[*] Compiling IBus engine shared library...${NC}"
    if [ -n "$SUDO_USER" ] && [ "$SUDO_USER" != "root" ]; then
        sudo -u "$SUDO_USER" cargo build --release -p odia-ibus
    else
        cargo build --release -p odia-ibus
    fi
fi

if [ -z "$APP_BIN" ]; then
    echo -e "${RED}[✗] Error: Failed to produce a valid Linux binary for ar-odia-app.${NC}"
    exit 1
fi

# Locate linguistic bundle
BUNDLE_FILE=""
if [ -f "$SCRIPT_DIR/data/odia_bundle.bin" ]; then
    BUNDLE_FILE="$SCRIPT_DIR/data/odia_bundle.bin"
elif [ -f "$ROOT_DIR/data/odia_bundle.bin" ]; then
    BUNDLE_FILE="$ROOT_DIR/data/odia_bundle.bin"
fi

if [ -z "$BUNDLE_FILE" ]; then
    echo -e "${RED}[✗] Error: Linguistic bundle data/odia_bundle.bin not found!${NC}"
    exit 1
fi

# Locate desktop & icon files
DESKTOP_FILE=""
ICON_FILE=""

if [ -f "$SCRIPT_DIR/ar-odia.desktop" ]; then
    DESKTOP_FILE="$SCRIPT_DIR/ar-odia.desktop"
elif [ -f "$ROOT_DIR/packaging/ar-odia.desktop" ]; then
    DESKTOP_FILE="$ROOT_DIR/packaging/ar-odia.desktop"
fi

if [ -f "$SCRIPT_DIR/ar-odia.svg" ]; then
    ICON_FILE="$SCRIPT_DIR/ar-odia.svg"
elif [ -f "$ROOT_DIR/packaging/ar-odia.svg" ]; then
    ICON_FILE="$ROOT_DIR/packaging/ar-odia.svg"
fi

echo -e "${GREEN}[✓] Using binary: $APP_BIN${NC}"
echo -e "${GREEN}[✓] Using bundle: $BUNDLE_FILE${NC}"

# 6. Install Files to System Locations
echo -e "${BLUE}[*] Installing application files...${NC}"

# Binaries
mkdir -p /usr/local/bin /usr/bin
install -m 755 "$APP_BIN" /usr/local/bin/ar-odia-app
ln -sf /usr/local/bin/ar-odia-app /usr/bin/ar-odia-app

if [ -n "$CLI_BIN" ] && [ -f "$CLI_BIN" ]; then
    install -m 755 "$CLI_BIN" /usr/local/bin/odia-cli
    ln -sf /usr/local/bin/odia-cli /usr/bin/odia-cli
fi

# Linguistic Bundle
mkdir -p /usr/share/ar-odia /usr/local/share/ar-odia
install -m 644 "$BUNDLE_FILE" /usr/share/ar-odia/odia_bundle.bin
install -m 644 "$BUNDLE_FILE" /usr/local/share/ar-odia/odia_bundle.bin

# Desktop Launcher
if [ -n "$DESKTOP_FILE" ] && [ -f "$DESKTOP_FILE" ]; then
    mkdir -p /usr/share/applications
    install -m 644 "$DESKTOP_FILE" /usr/share/applications/ar-odia.desktop
fi

# Application Icon
if [ -n "$ICON_FILE" ] && [ -f "$ICON_FILE" ]; then
    mkdir -p /usr/share/icons/hicolor/scalable/apps
    install -m 644 "$ICON_FILE" /usr/share/icons/hicolor/scalable/apps/ar-odia.svg
fi

# 7. Install IBus System-Wide Input Method
echo -e "${BLUE}[*] Installing IBus system-wide IME engine...${NC}"
IBUS_LIB="$ROOT_DIR/target/release/libodia_engine.so"
IBUS_DAEMON="$ROOT_DIR/crates/odia-ibus/daemon/ibus-engine-ar-odia"
IBUS_XML="$ROOT_DIR/crates/odia-ibus/component/ar-odia.xml"

if [ -f "$IBUS_LIB" ]; then
    mkdir -p /usr/lib64
    install -m 755 "$IBUS_LIB" /usr/lib64/libodia_engine.so
    install -m 755 "$IBUS_LIB" /usr/share/ar-odia/libodia_engine.so
fi

if [ -f "$IBUS_DAEMON" ]; then
    mkdir -p /usr/libexec
    install -m 755 "$IBUS_DAEMON" /usr/libexec/ibus-engine-ar-odia
fi

if [ -f "$IBUS_XML" ]; then
    mkdir -p /usr/share/ibus/component
    install -m 644 "$IBUS_XML" /usr/share/ibus/component/ar-odia.xml
fi

if which ibus >/dev/null 2>&1; then
    ibus write-cache --system &>/dev/null || true
fi

# Install uninstaller helper
mkdir -p /usr/local/share/ar-odia
cat << 'EOF' > /usr/local/share/ar-odia/uninstall.sh
#!/usr/bin/env bash
set -e
if [ "$EUID" -ne 0 ]; then
    echo "Administrative permissions required. Please run with sudo."
    exec sudo bash "$0" "$@"
fi
echo "Uninstalling AR Odia Input Tool..."
rm -f /usr/local/bin/ar-odia-app /usr/bin/ar-odia-app
rm -f /usr/local/bin/odia-cli /usr/bin/odia-cli
rm -f /usr/share/applications/ar-odia.desktop
rm -f /usr/share/icons/hicolor/scalable/apps/ar-odia.svg
rm -f /usr/lib64/libodia_engine.so
rm -f /usr/libexec/ibus-engine-ar-odia
rm -f /usr/share/ibus/component/ar-odia.xml
rm -rf /usr/share/ar-odia /usr/local/share/ar-odia

which update-desktop-database >/dev/null 2>&1 && update-desktop-database /usr/share/applications &>/dev/null || true
which gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f /usr/share/icons/hicolor &>/dev/null || true
which ibus >/dev/null 2>&1 && ibus write-cache --system &>/dev/null || true
echo "AR Odia Input Tool removed successfully."
EOF
chmod 755 /usr/local/share/ar-odia/uninstall.sh

# 8. Update Desktop Database & Icon Cache
echo -e "${BLUE}[*] Refreshing GNOME/KDE desktop and icon caches...${NC}"
if which update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications &>/dev/null || true
fi
if which gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f /usr/share/icons/hicolor &>/dev/null || true
fi

# 9. Register with GNOME Input Sources (Non-blocking with strict timeout)
if [ -n "$SUDO_USER" ] && [ "$SUDO_USER" != "root" ]; then
    USER_UID=$(id -u "$SUDO_USER" 2>/dev/null || echo "")
    if [ -n "$USER_UID" ] && [ -d "/run/user/$USER_UID" ]; then
        sudo -u "$SUDO_USER" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$USER_UID/bus" timeout 3 bash "$ROOT_DIR/scripts/register_ibus.sh" 2>/dev/null || true
    fi
fi

echo -e "\n${GREEN}${BOLD}======================================================${NC}"
echo -e "${GREEN}${BOLD}   AR Odia Input Tool & IBus Installed Successfully!  ${NC}"
echo -e "${GREEN}${BOLD}======================================================${NC}"
echo -e "You can now use Odia in two ways:"
echo -e ""
echo -e "  ${BOLD}1. System-Wide Typing (Chrome, Word, WhatsApp, Terminal, etc.):${NC}"
echo -e "     - Press ${BOLD}Super + Space${NC} to switch to ${BOLD}ଓ Odia (AR Phonetic)${NC}"
echo -e "     - (If not visible in Super+Space yet, run: ${BOLD}bash scripts/register_ibus.sh${NC})"
echo -e "     - Type English phonetically (e.g. ${BOLD}'namaskar'${NC} -> instant Odia popup)"
echo -e "     - Press ${BOLD}Space${NC} or ${BOLD}1-9${NC} to accept candidates"
echo -e "     - Press ${BOLD}Super + Space${NC} again to switch back to English"
echo -e ""
echo -e "  ${BOLD}2. Standalone Desktop App:${NC}"
echo -e "     - Open ${BOLD}'AR Odia Input Tool'${NC} from Applications or run ${BOLD}'ar-odia-app'${NC}"
echo -e ""
echo -e "To uninstall anytime: run ${BOLD}'sudo ./uninstall_fedora.sh'${NC}"
echo -e ""
