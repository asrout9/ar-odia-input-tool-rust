# AR Odia Input Tool - Pure Rust Edition

A modern, high-speed, 100% phonetic Odia (ଓଡ଼ିଆ) transliteration desktop editor, Windows TSF IME, and language engine rebuilt in **Rust**.

> **New to AR Odia Input Tool?** Read the step-by-step **[Beginner's Installation & User Guide (Windows, Linux, and macOS)](./USER_GUIDE.md)**.

---

## 🌟 Key Features

1. **Sub-Millisecond Linguistic Engine (`odia-core`)**:
   - **Average transliteration latency**: **~0.089 ms (89 microseconds) per word**!
   - 33,688 phonetic dictionary entries loaded from `data/odia_bundle.bin`.
   - Exact Soundex phonetic key algorithm and 26×26 asymmetric cost-weighted Levenshtein matrices.
   - Generative syllable beam search for words outside the dictionary.
   - Acronym auto-expansion (`ATM` $\to$ `ଏଟିଏମ`, `BBC` $\to$ `ବିବିସି`).
   - Intelligent numeral conversion (`2009` $\leftrightarrow$ `୨୦୦୯`) with session learning.
   - Punctuation transformation (`.` $\to$ `।`, `..` $\to$ `॥`).
   - Real-time adaptive session cache.

2. **Modern, Elegant Desktop Application (`odia-desktop`)**:
   - Cross-platform for **Windows, Linux (Ubuntu, Fedora, Debian) and macOS**.
   - Built on native OS webview with 100% OpenType complex Indic script text shaping (HarfBuzz / DirectWrite / CoreText).
   - Dynamic **Dark / Light theme** switching with Glassmorphism / Fluent styling.
   - Caret-following floating candidate popover box.
   - Interactive 8×11 **On-Screen Visual Keyboard** (toggle via `F1` or button).
   - Real-time word and character counter.
   - One-click clipboard copy with animated toasts.

3. **System-Wide Typing for Fedora & Linux (`odia-ibus`)**:
   - Native **IBus Input Method Engine** integration for Fedora 38+, 40+, 45+ and GNOME / KDE.
   - Type in Odia directly inside **Google Chrome, LibreOffice / Word, Firefox, Telegram, VS Code, and any Linux app** via `Super + Space`.
   - Floating candidate list at text cursor with number key shortcuts (1-9), Space acceptance, arrow navigation, and Odia Danda punctuation (`.` $\to$ `।`, `..` $\to$ `॥`).
   - Powered by the compiled Rust `libodia_engine.so` core for sub-millisecond transliteration.

4. **Flawless Fedora & Linux Distribution Support**:
   - Automated setup scripts for `dnf` and `apt`.
   - Ready-to-build `.rpm` and `.deb` packaging scripts.
   - One-command system installer: `sudo ./install_fedora.sh`.
   - Freedesktop standard desktop entry and scalable SVG icon.

---

## 📂 Project Organization

```
rust/
├── Cargo.toml                  # Cargo Workspace Root
├── .cargo/
│   └── config.toml             # MinGW & sparse registry configuration
├── crates/
│   ├── odia-core/              # Pure Rust transliteration library
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs          # Public module exports
│   │       ├── types.rs        # Unicode constants & Candidate structs
│   │       ├── soundex.rs      # Phonetic key generator & key variants
│   │       ├── edit_distance.rs# 26x26 DP cost scorer
│   │       ├── bundle.rs       # Binary language bundle reader
│   │       ├── dictionary.rs   # In-memory dictionary & OdiaToRoman
│   │       ├── syllable.rs     # Syllable beam search & suffix rules
│   │       ├── cache.rs        # Session learning cache
│   │       └── transliterator.rs# Master transliteration pipeline
│   │
│   ├── odia-cli/               # CLI regression test harness & benchmarking
│   │   ├── Cargo.toml
│   │   └── src/main.rs
│   │
│   └── odia-desktop/           # Modern Desktop UI Application
│       ├── Cargo.toml
│       ├── tauri.conf.json     # Window & application configuration
│       ├── src/main.rs         # Native IPC bridge
│       └── ui/                 # Modern Frontend (HTML5, CSS3, JS ES Modules)
│           ├── index.html
│           ├── styles/main.css # Fluent & Glassmorphism themes
│           └── src/
│               ├── app.js      # Caret tracker & keyboard listener
│               └── virtual_keyboard.js # 8x11 Odia visual keyboard
│
├── install_fedora.sh           # One-click Fedora Linux installer
├── uninstall_fedora.sh         # One-click Fedora Linux uninstaller
├── packaging/                  # Linux & distro packaging
│   ├── ar-odia.desktop         # Freedesktop entry
│   ├── ar-odia.svg             # High-DPI application icon
│   ├── debian/                 # Ubuntu/Debian control, postinst, postrm
│   └── rpm/                    # Fedora/RHEL .spec files (source & binary)
│       ├── ar-odia.spec
│       └── ar-odia-bin.spec
│
└── scripts/                    # Platform scripts
    ├── setup_ubuntu.sh         # Dependency installer for Ubuntu/Debian
    ├── setup_fedora.sh         # Dependency installer for Fedora/RHEL
    ├── build_linux.sh          # Build script for Linux
    ├── package_linux.sh        # Packaging script for .deb & tarball
    ├── package_fedora.sh       # Dedicated Fedora RPM & bundle packager
    ├── install_fedora.sh       # Fedora system installer
    └── uninstall_fedora.sh     # Fedora uninstaller
```

---

## 🚀 Quick Start & Building

### 1. Run the CLI Test Harness
To verify all transliteration test cases and benchmark latency:
```bash
cargo run --release -p odia-cli -- data/odia_bundle.bin
```

### 2. Run the Desktop Application (Windows, Linux, macOS)
```bash
cargo run --release -p odia-desktop
```

---

## 🐧 Linux Installation Guide

### Fedora / RHEL (Fedora 38+, 40+, 45+):

#### Option 1: Quick Standalone Installer
```bash
# 1. Install prerequisites (WebKit2GTK, Cargo, Rust, Noto Odia fonts)
bash scripts/setup_fedora.sh

# 2. Run the installer
sudo ./install_fedora.sh
```

#### Option 2: Build & Install Fedora RPM Package
```bash
bash scripts/package_fedora.sh
sudo dnf install ./dist/ar-odia-1.0.0-1*.rpm
```

### Ubuntu / Debian / Linux Mint:
```bash
# 1. Install prerequisites
bash scripts/setup_ubuntu.sh

# 2. Build binaries
bash scripts/build_linux.sh

# 3. Package as .deb
bash scripts/package_linux.sh
```

