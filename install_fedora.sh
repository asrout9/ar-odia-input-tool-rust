#!/usr/bin/env bash
# AR Odia Input Tool - Fedora Linux Quick Installer
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec bash "$SCRIPT_DIR/scripts/install_fedora.sh" "$@"
