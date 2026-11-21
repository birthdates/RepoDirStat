<div align="center">

<img src="./public/logo.svg" alt="RepoDirStat Logo" width="108" height="108" />

# RepoDirStat

**The WinDirStat & MacDirStat for Git Repositories**

An ultra-fast, cross-platform desktop application that visualizes codebase architecture, lines of code, and disk consumption using interactive squarified treemaps.

[![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-blue?style=flat-square&logo=apple&logoColor=white)](https://github.com/birthdates/RepoDirStat/releases/latest)
[![Latest Release](https://img.shields.io/github/v/release/birthdates/RepoDirStat?color=success&label=Release&style=flat-square&logo=github)](https://github.com/birthdates/RepoDirStat/releases/latest)
[![Tauri](https://img.shields.io/badge/Tauri-v2.0-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-DEA584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-18%20%7C%20TypeScript-61DAFB?style=flat-square&logo=react&logoColor=black)](https://react.dev/)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPLv3-blue.svg?style=flat-square&logo=gnu)](LICENSE)

<br />

[![Download](https://img.shields.io/badge/📥_Download_Latest_Release-v0.1.0-238636?style=for-the-badge&logo=github&logoColor=white)](https://github.com/birthdates/RepoDirStat/releases/latest)

<br />

<img src="./assets/preview.jpg" alt="RepoDirStat App Preview" width="100%" style="border-radius: 10px; box-shadow: 0 10px 30px rgba(0,0,0,0.5);" />

</div>

---

## 📖 Overview

**RepoDirStat** brings the beloved disk-usage visualization of **WinDirStat** and **MacDirStat** directly to software engineering and Git repositories. 

Instead of only measuring raw disk bytes, **RepoDirStat** analyzes your project through a dual lens:
1. **Lines of Code (LOC)**: High-speed, non-blank line counting for programming languages.
2. **Physical Disk Size**: File and directory byte sizes for tracking bloat, assets, and dependencies.

Everything is rendered in a responsive, modern dark-mode interface with interactive squarified treemaps, expandable directory trees, and GitHub-style language breakdowns.

---

## ✨ Features

### 🔲 Dual-Metric Interactive Treemap
- **Toggle Metric on the Fly**: Seamlessly switch between **Lines of Code (LOC)** mode and **File Size** mode with one click or keyboard shortcuts (`⌘1` / `⌘2`).
- **Squarified Layout**: Employs the Bruls-Huizing-van Wijk algorithm to maintain optimal aspect ratios for tiles.
- **Authentic GitHub Colors**: Every programming language is rendered with its official GitHub language color and gradient cushion depth.
- **Deep Zoom & Breadcrumbs**: Double-click any folder tile to zoom into its sub-hierarchy with a persistent breadcrumb trail to navigate back up (`⌘0` to reset zoom).

### 🌳 Directory Tree Structure
- **Synchronized Hierarchy**: Expand and collapse folders to inspect LOC and file size simultaneously.
- **Sort Modes**: Sort by **Lines of Code (Default)**, **File Size**, or **Alphabetical Name**.
- **Proportional Mini-Bars**: Instantly spot which directories dominate the codebase.
- **Non-Code Dimming & Filter**: Non-code files (lockfiles, configs, docs) are grayed out, and can be toggled hidden entirely with the **`[ Code ]`** button or `⌘H`.
- **Live Search**: Filter files and folders in real time.

### 📊 GitHub-Style Language & Category Breakdown
- **Stacked Language Bar**: Authentic multi-segment progress bar reflecting exact language proportions.
- **Comprehensive Metrics**: Displays formatted comma LOC next to total repository LOC (e.g. `1,995 / 1,995 LOC`), file count, and file size contribution.
- **MacDirStat Category Breakdown**: Categorizes assets into **Code**, **Config**, **Documentation**, **Assets / Images**, **Archives**, and **Binaries**.

### ⚡ Blazing Fast Rust Engine
- **Near-Instant Scanning**: Analyzes thousands of files in milliseconds (e.g., *64 files scanned in 4ms*).
- **Git & Binary Aware**: Automatically respects `.gitignore` rules, excludes hidden `.git` internal objects, and detects binary files to prevent miscounts.
- **200+ Recognized Languages & Formats**: Covers Systems (C, C++, Rust, Zig, Go), Web (TypeScript, JavaScript, Vue, Svelte, Astro), Mobile (Swift, Kotlin, Flutter), DevOps (Terraform, Bicep, Nix, Dockerfile), Scientific, Shaders, Smart Contracts, and more.

---

## ⌨️ Keyboard Shortcuts & Menus

RepoDirStat features full integration with the native OS menu bar across macOS, Windows, and Linux:

| Shortcut | Action | Menu Location |
| :--- | :--- | :--- |
| `⌘O` / `Ctrl+O` | **Open Folder...** (Native Dialog) | `File → Open Folder...` |
| `⌘R` / `Ctrl+R` | **Rescan Repository** | `File → Rescan Repository` |
| `⌘W` / `Ctrl+W` | **Close Window** | `File → Close Window` |
| `⇧⌘C` / `Ctrl+Shift+C` | **Copy Selected Path** | `Edit → Copy Selected Path` |
| `⌘1` / `Ctrl+1` | **Lines of Code (LOC) Mode** | `View → Lines of Code Mode` |
| `⌘2` / `Ctrl+2` | **File Size Mode** | `View → File Size Mode` |
| `⌘H` / `Ctrl+H` | **Toggle Hide Non-Code Files** | `View → Toggle Hide Non-Code Files` |
| `⌘0` / `Ctrl+0` | **Reset Treemap Zoom** | `View → Reset Treemap Zoom` |
| `⌃⌘F` / `F11` | **Toggle Full Screen** | `View → Toggle Full Screen` |

---

## 🛠️ Tech Stack

- **Desktop Runtime**: [Tauri 2](https://v2.tauri.app/) (Lightweight, low memory, zero Chromium overhead)
- **Backend**: Rust 2021, `walkdir`, `ignore`, `serde`, `serde_json`
- **Frontend**: React 18, TypeScript, Tailwind CSS, Vite
- **Icons & UI**: Lucide Icons, Custom Vector SVG App Icons

---

## 📥 Installation

### Option 1: Pre-Built Desktop Binaries (Recommended)

Download the ready-to-run package for your operating system from the **[Latest Release](https://github.com/birthdates/RepoDirStat/releases/latest)**:

| Platform | Download File | Installation Instructions |
| :--- | :--- | :--- |
| **macOS** (Apple Silicon / Intel) | `.dmg` or `.app.tar.gz` | Open the `.dmg` disk image and drag **RepoDirStat** into your `/Applications` folder. *(If prompted about unidentified developers on first launch, right-click the app and choose **Open**).* |
| **Windows** (x64 / arm64) | `.msi` or `.exe` | Run the installer setup wizard and launch **RepoDirStat** from the Start Menu or Desktop shortcut. |
| **Linux** (Debian, Ubuntu, Arch, Fedora) | `.AppImage` or `.deb` | For **AppImage**: make executable and run: <br/>`chmod +x RepoDirStat*.AppImage && ./RepoDirStat*.AppImage`<br/>For **Debian/Ubuntu**: `sudo dpkg -i repodirstat*.deb` |

---

### Option 2: Build and Install from Source

If you prefer building from source or contributing to development:

#### Prerequisites

- [Node.js](https://nodejs.org/) (v18.0 or higher) & `npm`
- [Rust & Cargo](https://rustup.rs/) (v1.75 or higher)
- **Linux only**: WebKitGTK and system build dependencies:
  ```bash
  # Debian / Ubuntu
  sudo apt-get install libwebkit2gtk-4.1-dev build-essential curl wget file libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

#### Steps

1. **Clone the repository**:
   ```bash
   git clone https://github.com/birthdates/RepoDirStat.git
   cd RepoDirStat
   ```

2. **Install frontend dependencies**:
   ```bash
   npm install
   ```

3. **Run in development mode**:
   ```bash
   # Launch full desktop app with live reload
   npm run tauri dev
   ```

4. **Build production standalone binary & installer**:
   ```bash
   npm run tauri build
   ```
   The compiled binaries and installers will be generated in:
   ```text
   src-tauri/target/release/bundle/
   ├── dmg/        # macOS disk images (.dmg)
   ├── macos/      # Standalone macOS application (RepoDirStat.app)
   ├── msi/        # Windows MSI installer (.msi)
   ├── nsis/       # Windows NSIS setup (.exe)
   ├── deb/        # Debian/Ubuntu package (.deb)
   └── appimage/   # Linux universal executable (.AppImage)
   ```

---

## 🚀 Running in Web-Only Mode

You can also run the user interface in a standard web browser (uses built-in repository sample data for testing and design):

```bash
npm run dev
```
Open [http://localhost:5173](http://localhost:5173) in your browser.

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0** (GPL-3.0) — see the [LICENSE](LICENSE) file for details.
