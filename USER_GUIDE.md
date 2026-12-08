# AR Odia Input Tool — Beginner's Installation & User Guide

**Welcome!** **AR Odia Input Tool (ଓଡ଼ିଆ ଇନପୁଟ ଟୁଲ)** lets you type in **Odia (ଓଡ଼ିଆ)** easily using your regular English keyboard. You simply type how an Odia word *sounds* in English (for example, `namaskar`), and the app instantly suggests Odia spellings (`ନମସ୍କାର`) that you can pick with a single key or click.

> **Tip for complete beginners:** You do **not** need to memorize an Odia keyboard layout to use this app. Type English phonetically, press `Space` to accept the top Odia word, and use the built-in **Visual Keyboard (`F1`)** only when you want to click individual Odia letters.

---

## Which Features Work on Each Operating System?

| Operating System | Standalone Desktop App | System-Wide Typing (Type directly inside Chrome, Word, etc.) | Best Way to Get Started |
|---|---|---|---|
| **Windows 10 / 11** | Yes (`AR Odia Input Tool`) | Yes (Windows TSF IME via `Win + Space`) | Run the `.exe` installer |
| **Fedora Linux / RHEL** | Yes (`ar-odia-app`) | **Yes (Native IBus IME via `Super + Space`)** | Run `sudo ./install_fedora.sh` or install `.rpm` |
| **Ubuntu / Debian / Mint** | Yes (`ar-odia-app`) | Standalone App (Copy Text) | Install `.deb` package |
| **macOS (Apple Silicon & Intel)** | Yes (`odia-desktop`) | Standalone App (Copy Text) | Build with Cargo |

*\*Note: On Linux and macOS, type your paragraph in the **AR Odia Input Tool** window, click **Copy Text**, and paste (`Ctrl + V` on Linux / `Cmd + V` on macOS) into your browser, document, or chat app.*

---

## 1. Windows Installation & Setup (Windows 10 / 11)

### Option A: Easy Installer (Recommended for Most Users)

1. Double-click **`AR_Odia_Input_Tool_Setup_v1.0.0.exe`** (found in `dist\` or downloaded from releases).
2. When Windows asks *"Do you want to allow this app to make changes to your device?"*, click **Yes** (Administrator permission is needed to register the system-wide keyboard).
3. On the **Select Additional Tasks** screen:
   - Keep **"Register Windows Text Services Framework (TSF) Input Method"** checked so you can type Odia directly inside Chrome, Edge, Word, Notepad, WhatsApp, and VS Code.
   - Optionally check **"Create a desktop shortcut"**.
4. Click **Next** -> **Install** -> **Finish**.

### Option B: Portable / No-Installer Launch

If you just want to try the editor without installing anything system-wide, double-click **`bin\ar_odia_app.exe`**.

### Enabling System-Wide Typing on Windows (`Win + Space`)

After installation, you can type Odia in **any Windows app**:

1. Click into any text box (for example, Notepad, Microsoft Word, or your web browser).
2. Press **`Windows Key + Space`** (or click the language indicator near the bottom-right clock, usually `ENG`).
3. Choose **ଓଡ଼ିଆ / Odia — AR Odia Input Tool**.
4. Start typing in English! A small Odia suggestion box will appear right next to your cursor.
5. Press **`Win + Space`** again anytime to switch back to English (`ENG`).

> **Didn't see "AR Odia Input Tool" in `Win + Space`?**
> 1. Right-click **`scripts\install_tsf.bat`** inside the project/install folder and click **"Run as administrator"**.
> 2. If it still does not appear immediately, sign out of Windows and sign back in once so Windows refreshes its language bar.

### Uninstalling on Windows

- Open **Windows Settings -> Apps -> Installed apps**, search for **AR Odia Input Tool**, and click **Uninstall**. This cleanly removes both the desktop app and the system-wide IME.
- If you registered manually with `scripts\install_tsf.bat`, right-click **`scripts\uninstall_tsf.bat`** and choose **"Run as administrator"**.

---

## 2. Linux Installation & Setup (Ubuntu, Debian, Mint, Fedora, RHEL)

The pure-Rust edition provides a fast native **Standalone Desktop App (`ar-odia-app`)** that integrates into your Linux applications menu.

### Step 1: Install Rust (If Not Installed Yet)

Open **Terminal** and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Press `1` (default installation), and when it finishes, reload your shell environment:

```bash
source "$HOME/.cargo/env"
```

### Step 2: Install System Libraries & Odia Fonts

From the repository root folder (`odia-input-tool`):

- **On Ubuntu, Debian, or Linux Mint:**
  ```bash
  bash scripts/setup_ubuntu.sh
  ```
- **On Fedora or RHEL:**
  ```bash
  bash scripts/setup_fedora.sh
  ```

*(This installs GTK3, WebKit2GTK, Cargo/Rust, RPM build tools, and Odia fonts such as Noto Sans Oriya so Odia script renders crisply instead of empty boxes.)*

### Step 3: Install the Application on Fedora / RHEL

#### Option A: Quick Standalone Installer (Fastest & Simplest)
Run the one-step installer script directly:
```bash
sudo ./install_fedora.sh
```
*(This automatically verifies dependencies via DNF, installs binaries to `/usr/local/bin`, installs the linguistic bundle to `/usr/share/ar-odia`, registers the Freedesktop application launcher and SVG icon, and updates system desktop and icon caches.)*

#### Option B: Build & Install Native Fedora RPM Package (`.rpm`)
```bash
bash scripts/package_fedora.sh
sudo dnf install ./dist/ar-odia-1.0.0-1*.rpm
```

#### Option C: Ubuntu / Debian / Linux Mint (`.deb` Package)
```bash
bash scripts/package_linux.sh
sudo apt install ./dist/ar-odia-input-tool_1.0.0_amd64.deb
```

#### Option D: Run Directly from Source Without Installing
```bash
cargo run --release -p odia-desktop
```

### Enabling & Using System-Wide Typing on Fedora (`Super + Space`)

After running `sudo ./install_fedora.sh` or installing the RPM, you can type in Odia across **any application** (Google Chrome, LibreOffice, Firefox, Telegram, VS Code, Discord, Terminal, etc.):

1. Press **`Super + Space`** (Windows key + Space) to switch your input method.
2. Select **`ଓ Odia (AR Phonetic Transliteration)`** (you will see the Odia letter **ଓ** in your top GNOME panel indicator).
3. Click into any text box (e.g. search bar in Chrome, a document in LibreOffice Writer, or a chat in WhatsApp/Telegram) and start typing in English!
4. An instant, floating Odia suggestion candidate box will appear directly at your cursor:
   - Type **`namaskar`** -> suggestions `1. ନମସ୍କାର`, `2. ନମସ୍କର`, etc. appear.
   - Press **`Space`** to accept candidate #1 with a space.
   - Or press **`1` through `9`** to pick any candidate directly.
   - Press **`Enter`** to accept candidate #1 without adding an extra space.
   - Press **`.`** to insert the Odia Danda punctuation (`।`). Pressing **`.`** again transforms it to Double Danda (`॥`).
   - Use **`Up` / `Down` arrow keys** to highlight other candidates.
   - Press **`Escape`** anytime to dismiss the candidate popup.
5. Press **`Super + Space`** again anytime to switch back to your standard English keyboard.

> **Tip:** If `ar-odia` does not appear in your language switcher immediately, run:
> ```bash
> bash scripts/register_ibus.sh
> ```
> Or go to **GNOME Settings -> Keyboard -> Input Sources**, click **Add (`+`)**, choose **Odia (India)**, and select **Odia (AR Phonetic Transliteration)**.

---

## 3. macOS Installation & Setup (Apple Silicon & Intel)

On macOS, you run the native **Standalone Desktop App (`odia-desktop`)** powered by Rust and macOS WebKit/CoreText.

### Step 1: Install Apple's Command Line Tools

Open **Terminal** (`Cmd + Space`, type `Terminal`, press `Enter`) and run:

```bash
xcode-select --install
```

Click **Install** in the dialog if prompted (skip this if it says tools are already installed).

### Step 2: Install Rust

In Terminal, run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Choose option `1`, then load Cargo into your current Terminal session:

```bash
source "$HOME/.cargo/env"
```

### Step 3: Build and Run the App

Navigate into the `rust` directory inside the project folder and launch the app:

```bash
cd rust
cargo run --release -p odia-desktop
```

*(The very first build compiles dependencies and takes a couple of minutes; future launches are nearly instant.)*

### Optional: Build a Standalone Binary or `.app` Bundle

- **Compiled binary only:**
  ```bash
  cd rust
  cargo build --release -p odia-desktop
  ```
  Run anytime with `./rust/target/release/odia-desktop`.
- **Native macOS `.app` bundle (for Applications folder / Dock):**
  ```bash
  cargo install tauri-cli --version "^2"
  cd rust/crates/odia-desktop
  cargo tauri build
  ```
  Your `.app` bundle will be created inside `rust/target/release/bundle/macos/`.

---

## 4. How to Use AR Odia Input Tool (Beginner Tutorial)

### A. Typing Phonetic Odia Step by Step

1. Open **AR Odia Input Tool** (or switch to it with `Win + Space` on Windows).
2. Click inside the white/dark text area and type an English spelling of an Odia word, such as:
   - `namaskar` -> shows **1. ନମସ୍କାର**, plus related matches.
3. Choose the word you want:
   - Press **`Space`** to accept the highlighted word and add a space ready for the next word.
   - Press **`Enter`** to accept the highlighted word *without* adding a space.
   - Press a **number key** (`1`–`7` in the Desktop App; `1`–`9` or `0` in the Windows system-wide IME) or **click** a word in the popup to pick a specific suggestion immediately.
   - Use **`↑` / `↓`** (or `←` / `→`) to highlight a different suggestion, and **`Page Up` / `Page Down`** to flip through more pages of candidates.
   - Press **`Esc`** if you actually want to keep the raw English word instead of converting it.

### B. Useful Typing Tricks & Shortcuts

| What You Type | Result | Why / How It Works |
|---|---|---|
| `namaskar` + `Space` | `ନମସ୍କାର ` | Standard phonetic dictionary lookup |
| `odia` | `ଓଡ଼ିଆ` | Automatically chooses `ଡ଼ି` when appropriate |
| `bhArat` | `ଭାରତ` | Capital `A` hints a long vowel (`ଆ` / `ା`) when both short (`ଭରତ`) and long (`ଭାରତ`) exist |
| `ramayan` | `ରାମାୟଣ` | Handles retroflex letters (`ଣ`, `ଟ`, `ଠ`, `ଡ`, `ଢ`) automatically |
| `shanti` | `ଶାନ୍ତି` | Forms Odia conjuncts (`ନ୍ତି`) automatically |
| `ATM` | `ଏଟିଏମ` | Writing in **ALL CAPS** expands English letters as an acronym |
| `2009` | `2009` / `୨୦୦୯` | Offers both Odia numerals (`୨୦୦୯`) and English digits; remembers whichever you pick during your session |
| `.` (single period) | `। ` | Converts a period into an Odia **Danda (`।`)** |
| `..` (two periods) | `॥ ` | Pressing `.` again right after a standalone `।` replaces it with a **Double Danda (`॥`)** |

> **Smart Session Memory:** If a word has multiple valid spellings and you pick candidate `#2` or `#3`, the engine remembers your preference for the rest of your session and puts your preferred word at `#1` next time!

### C. Keyboard Controls Reference

| Key | Desktop App (`ar_odia_app` / `odia-desktop`) | Windows System IME (`Win + Space`) |
|---|---|---|
| **`Space`** | Insert highlighted word + space | Insert highlighted word + space |
| **`Enter`** | Insert highlighted word (no space) | Insert highlighted word (no space) |
| **`1` – `7`** | Pick candidate #1 to #7 on current page | *(Windows IME supports **`1` – `9`** and **`0`** for #10)* |
| **`↑` / `↓` / `←` / `→`** | Move selection in popup | Move selection in popup |
| **`PgUp` / `PgDn`** | Next / Previous candidate page | Next / Previous candidate page |
| **`Backspace`** | Delete last English letter | Delete last English letter |
| **`Esc`** | Close popup, keep raw English letters | Cancel composing buffer |
| **`F1`** | Open / Close On-Screen Visual Keyboard | Open / Close On-Screen Visual Keyboard |

### D. Desktop App Toolbar Buttons

Inside the **AR Odia Input Tool** window:

- **`🌙` / `☀` (Theme Button, top-right):** Switch between **Dark Mode** and **Light Mode** (saved automatically).
- **`⌨ Visual Keyboard (F1)`:** Opens the clickable 8×11 Odia letter grid at the bottom of the window.
- **`Copy Text`:** Copies everything in the editor to your clipboard (`Ctrl + V` / `Cmd + V` to paste anywhere).
- **`Clear`:** Empties the editor so you can start fresh.
- **Word & Character Counter (top-right):** Shows live word and character counts.

---

## 5. Using the On-Screen Visual Keyboard (`F1`)

If you ever need a rare letter, symbol, or want to build a word character by character:

1. Press **`F1`** (or click **`Visual Keyboard (F1)`** in the Desktop App).
2. Click any **consonant** (e.g., `କ`) to insert it.
3. Click a **vowel sign (matra)** (`◌ା`, `◌ି`, `◌ୀ`, `◌ୁ`, `◌ୂ`, `◌ୃ`, `◌େ`, `◌ୈ`, `◌ୋ`, `◌ୌ`) *after* a consonant to attach that sound (e.g., `କ` + `◌ି` = `କି`).
4. Click **Virama (`◌୍`)** between two consonants to join them into a conjunct (for example, `କ` + `◌୍` + `ତ` = `କ୍ତ`).
5. Click **`Done`**, **`×`**, or press **`F1`** again to close the visual keyboard.

---

## 6. Troubleshooting (Common Beginner Questions)

- **I see empty boxes (`□□□`) instead of Odia characters (Linux):**
  Your system is missing an Odia font. Run `sudo apt install fonts-noto-core fonts-orya-extra` (Ubuntu/Debian) or `sudo dnf install google-noto-sans-oriya-fonts` (Fedora), then reopen the app.
- **The Windows desktop app fails to start on an older Windows 10 PC:**
  Install Microsoft's free **Edge WebView2 Runtime** (already built into Windows 11 and most updated Windows 10 PCs), then launch `AR Odia Input Tool` again.
- **On Windows, the popup is typing English inside Chrome or Word:**
  Make sure you switched the keyboard language to **AR Odia Input Tool** using **`Win + Space`**. If only English appears, reinstall or run **`scripts\install_tsf.bat`** as Administrator.
- **How do I type an English word in the middle of an Odia sentence?**
  Type the English word and press **`Esc`** (in the Desktop App, your typed English word stays intact and the suggestion box closes) — or on Windows TSF press **`Win + Space`** to toggle briefly to `ENG` and back.
- **How do I verify the transliteration engine from Terminal / PowerShell?**
  Run `odia-cli.exe data\odia_bundle.bin` (Windows) or `cargo run --release -p odia-cli -- ../data/odia_bundle.bin` (from `rust/`) to run the built-in word verification tests.

