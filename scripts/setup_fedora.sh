#!/bin/bash
set -e

echo "=== Installing AR Odia Input Tool Prerequisites for Fedora / RHEL ==="
sudo dnf install -y \
    gcc \
    gcc-c++ \
    make \
    curl \
    wget \
    file \
    openssl-devel \
    gtk3-devel \
    webkit2gtk4.1-devel \
    libappindicator-gtk3-devel \
    librsvg2-devel \
    ibus-devel \
    ibus \
    google-noto-sans-oriya-fonts \
    cargo \
    rust \
    rpm-build \
    desktop-file-utils

echo "=== System prerequisites installed successfully! ==="

