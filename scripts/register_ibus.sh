#!/usr/bin/env bash
# ==============================================================================
# AR Odia Input Tool - Register IBus System-Wide Input Method on Fedora / GNOME
# Run as regular user in your graphical desktop session.
# ==============================================================================
set -e

GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
NC='\033[0m'

echo -e "${BLUE}${BOLD}=== Registering AR Odia System-Wide Typing for Fedora ===${NC}"

# 1. Check if IBus component is installed
if [ ! -f /usr/share/ibus/component/ar-odia.xml ]; then
    echo -e "${YELLOW}[!] Notice: /usr/share/ibus/component/ar-odia.xml not found.${NC}"
    echo -e "${YELLOW}    Please run 'sudo ./install_fedora.sh' first to install the system files.${NC}"
    exit 1
fi

# 2. Update IBus cache with strict timeout (guarantees no hanging)
if which ibus >/dev/null 2>&1; then
    echo -e "${BLUE}[*] Refreshing IBus registry...${NC}"
    timeout 2 ibus write-cache &>/dev/null || true
    # Trigger reload/restart in background so it never blocks
    (timeout 2 ibus restart &>/dev/null || true) &
fi

# 3. Add ar-odia to GNOME input sources
if which gsettings >/dev/null 2>&1; then
    CURRENT=$(timeout 2 gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || echo "[]")
    if [[ "$CURRENT" != *"ar-odia"* ]]; then
        echo -e "${BLUE}[*] Adding Odia to GNOME keyboard input sources...${NC}"
        NEW_SOURCES=$(python3 -c "
import ast
try:
    srcs = ast.literal_eval('''$CURRENT''')
except Exception:
    srcs = [('xkb', 'us')]
if ('ibus', 'ar-odia') not in srcs:
    srcs.append(('ibus', 'ar-odia'))
print(repr(srcs))
")
        timeout 2 gsettings set org.gnome.desktop.input-sources sources "$NEW_SOURCES" 2>/dev/null || true
        echo -e "${GREEN}[✓] Added 'ar-odia' to active keyboard layouts.${NC}"
    else
        echo -e "${GREEN}[✓] 'ar-odia' is already registered in GNOME input sources.${NC}"
    fi
fi

echo -e "\n${GREEN}${BOLD}======================================================${NC}"
echo -e "${GREEN}${BOLD}   System-Wide Typing Ready!                           ${NC}"
echo -e "${GREEN}${BOLD}======================================================${NC}"
echo -e "How to use:"
echo -e "  1. Press ${BOLD}Super + Space${NC} (or click language indicator in top bar)"
echo -e "  2. Select ${BOLD}'Odia (AR Phonetic Transliteration)'${NC} (marked with ${BOLD}ଓ${NC})"
echo -e "  3. Open ${BOLD}Chrome, LibreOffice, Firefox, VS Code, or any app${NC} and start typing in English!"
echo -e "     - Example: type ${BOLD}'namaskar'${NC} -> instant Odia suggestion popup appears"
echo -e "     - Press ${BOLD}Space${NC} to accept candidate #1 with space"
echo -e "     - Or press ${BOLD}1-9${NC} to select a specific candidate"
echo -e "  4. Press ${BOLD}Super + Space${NC} again anytime to switch back to English."
echo -e ""
