#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

echo "====================================================="
echo "  Building AR Odia Input Tool (Rust) for Linux       "
echo "====================================================="

cd "$RUST_ROOT"

# Check bundle existence
BUNDLE_PATH="$RUST_ROOT/data/odia_bundle.bin"
if [ ! -f "$BUNDLE_PATH" ]; then
    echo "[!] Linguistic bundle not found at $BUNDLE_PATH!"
    exit 1
fi

echo "[1/3] Building pure Rust core and CLI test harness..."
cargo build --release -p odia-cli

echo "[2/3] Running verification test suite..."
cargo run --release -p odia-cli -- "$BUNDLE_PATH"

echo "[3/3] Building Modern Desktop GUI Application..."
cargo build --release -p odia-desktop

echo "====================================================="
echo "  Build Completed Successfully!                      "
echo "  Binaries created at:                               "
echo "    - $RUST_ROOT/target/release/odia-cli             "
echo "    - $RUST_ROOT/target/release/odia-desktop         "
echo "====================================================="

