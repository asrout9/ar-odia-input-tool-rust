#!/usr/bin/env bash
# ==============================================================================
# AR Odia Input Tool - Fedora Linux Uninstaller
# ==============================================================================
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
NC='\033[0m'

if [ "$EUID" -ne 0 ]; then
    echo -e "${YELLOW}[*] Administrative permissions required to uninstall.${NC}"
    exec sudo bash "$0" "$@"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

echo -e "${YELLOW}[*] Removing AR Odia Input Tool from Fedora system...${NC}"

# Unregister from GNOME input sources
if [ -n "$SUDO_USER" ] && [ "$SUDO_USER" != "root" ]; then
    sudo -u "$SUDO_USER" bash "$ROOT_DIR/scripts/unregister_ibus.sh" 2>/dev/null || true
else
    bash "$ROOT_DIR/scripts/unregister_ibus.sh" 2>/dev/null || true
fi

rm -f /usr/local/bin/ar-odia-app /usr/bin/ar-odia-app
rm -f /usr/local/bin/odia-cli /usr/bin/odia-cli
rm -f /usr/share/applications/ar-odia.desktop
rm -f /usr/share/icons/hicolor/scalable/apps/ar-odia.svg
rm -f /usr/lib64/libodia_engine.so
rm -f /usr/libexec/ibus-engine-ar-odia
rm -f /usr/share/ibus/component/ar-odia.xml
rm -rf /usr/share/ar-odia /usr/local/share/ar-odia

if which update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications &>/dev/null || true
fi
if which gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f /usr/share/icons/hicolor &>/dev/null || true
fi
if which ibus >/dev/null 2>&1; then
    ibus write-cache --system &>/dev/null || true
    ibus restart &>/dev/null || true
fi

echo -e "${GREEN}${BOLD}[✓] AR Odia Input Tool has been completely uninstalled.${NC}"
