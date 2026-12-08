#!/bin/bash
set -e

echo "=== Installing AR Odia Input Tool Prerequisites for Ubuntu / Debian ==="
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    libibus-1.0-dev \
    ibus \
    fonts-noto-core \
    fonts-orya-extra

echo "=== System prerequisites installed successfully! ==="

