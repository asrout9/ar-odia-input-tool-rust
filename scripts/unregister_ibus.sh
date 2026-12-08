#!/usr/bin/env bash
# ==============================================================================
# AR Odia Input Tool - Remove IBus Input Method from GNOME Input Sources
# ==============================================================================
set -e

GREEN='\033[0;32m'
BLUE='\033[0;34m'
BOLD='\033[1m'
NC='\033[0m'

if which gsettings >/dev/null 2>&1; then
    CURRENT=$(gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || echo "[]")
    if [[ "$CURRENT" == *"ar-odia"* ]]; then
        NEW_SOURCES=$(python3 -c "
import ast
try:
    srcs = ast.literal_eval('''$CURRENT''')
except Exception:
    srcs = [('xkb', 'us')]
srcs = [s for s in srcs if s != ('ibus', 'ar-odia')]
if not srcs:
    srcs = [('xkb', 'us')]
print(repr(srcs))
")
        gsettings set org.gnome.desktop.input-sources sources "$NEW_SOURCES"
        echo -e "${GREEN}[✓] Removed 'ar-odia' from GNOME input sources.${NC}"
    fi
fi

if which ibus >/dev/null 2>&1; then
    ibus restart &>/dev/null || true
fi
