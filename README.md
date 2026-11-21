# RepoDirStat 📊

> **The WinDirStat & MacDirStat for Git Repositories**  
> A fast, cross-platform desktop application built with **Tauri 2**, **Rust**, and **React** that visualizes your repository’s codebase using Lines of Code (LOC) and file sizes.

---

## ✨ Features

- **Lines of Code (LOC) Engine**:
  - High-performance Rust scanner that counts non-blank lines of code.
  - Supports all major programming languages: C, C++, C#, Java, Kotlin, Rust, Go, JavaScript, TypeScript, JSX, TSX, Python, Ruby, PHP, Swift, Shell, HTML, CSS, SCSS, SQL, and more.
  - Automatically respects `.gitignore` rules, excludes hidden `.git` internal objects, and skips binary assets.

- **Dual-Metric Treemap (Inspired by MacDirStat & WinDirStat)**:
  - Interactive **Squarified Treemap** that can be sized by **Lines of Code (LOC)** or **File Size** with a single click.
  - Visual blocks color-coded according to official GitHub language palettes with subtle gradient depth.
  - Dynamic tooltips and breadcrumb trail navigation (click to inspect, double-click to drill down into any folder).

- **Left Hierarchical Tree Table**:
  - Full directory tree with expandable/collapsible folders.
  - Displays **both LOC and File Size** for every file and folder.
  - Instant toggle to sort tree by **LOC (Default)**, **File Size**, or **Alphabetical**.
  - Proportional visual bars indicating each folder's share of the repository.
  - Real-time search filter.

- **Right Inspector & GitHub-Style Language Breakdown**:
  - Selected item inspector displaying name, path, LOC, size, files count, and directories count.
  - One-click **"Copy Path"** and **"Reveal in Finder / File Manager"**.
  - **GitHub-authentic multi-color language progress bar**.
  - Language list featuring:
    - Official GitHub language color dot
    - Percentage share of the codebase
    - **Formatted comma number of LOC next to total repository LOC** (e.g. `147,100 / 248,620 LOC`)
    - **Total file size contributed** by that language (e.g. `50.7 MB / 89.5 MB`)
  - **Category Breakdown** (Code, Documentation, Config & Data, Assets, Binaries) with segmented visualization.

---

## 🚀 Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+)
- [Rust & Cargo](https://rustup.rs/) (v1.75+)

### Quick Start (Development)

1. Clone or navigate to the repository:
   ```bash
   cd RepoDirStat
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Run in Desktop Tauri Mode:
   ```bash
   npm run tauri dev
   ```

4. Or run the Web Preview in browser:
   ```bash
   npm run dev
   ```

---

## 📦 Building for Production

To produce an optimized native application for your operating system:

```bash
npm run tauri build
```

This compiles:
- **macOS**: `.app` and `.dmg` bundle
- **Windows**: `.msi` and `.exe` installer
- **Linux**: `.deb`, `.AppImage`, and `.rpm`

---

## 🛠️ Tech Stack

- **Desktop Framework**: [Tauri 2](https://v2.tauri.app/)
- **Backend / Scanner**: Rust, `walkdir`, `ignore`, `serde`
- **Frontend**: React 18, TypeScript, Tailwind CSS, Lucide Icons, Vite
- **Treemap Layout**: Squarified Treemap Algorithm (Bruls, Huizing, van Wijk)

---

## 📄 License

MIT
