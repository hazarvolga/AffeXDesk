# AffeXDesk

**English** · [Türkçe](./README.tr.md)

**Open-Source Developer & Founder Mission Control** — built with **Tauri 2**, **Rust**, **React 19**, **TypeScript**, **Three.js (WebGL2)**, **GSAP**, and local **SQLite**.

[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](./LICENSE)
[![Tauri 2](https://img.shields.io/badge/Tauri-2.x-38bdf8.svg)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-Stable-f59e0b.svg)](https://www.rust-lang.org/)
[![React 19](https://img.shields.io/badge/React-19-61dafb.svg)](https://react.dev/)
[![Platforms](https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Linux-71717a.svg)](#installation--development)

> Zero cloud lock-in. No personal paths hardcoded. Zero telemetry sent off your machine.  
> Everything runs natively on your workstation with strict safety guards and a sharp, flat near-black granite interface.

<p align="center">
  <img src="./docs/screenshots/01-boot-hud.png" alt="AffeXDesk Tactical Lidar Boot HUD & Real-Data Matrix Rain" width="100%" />
</p>

## Visual Tour

<table>
  <tr>
    <td width="50%">
      <img src="./docs/screenshots/02-overview.png" alt="Mission Control Overview" />
      <p align="center"><strong>Mission Control Overview</strong> — Live CPU, RAM, Disk, Thermal, Zombie Processes & Reclaimable Workspaces</p>
    </td>
    <td width="50%">
      <img src="./docs/screenshots/03-projects.png" alt="Workspace & Project Hub" />
      <p align="center"><strong>Project Hub</strong> — Multi-stack detection, Git status, live URL uptime & clickable cache chips</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="./docs/screenshots/04-disk-analyzer.png" alt="Visual Disk Analyzer" />
      <p align="center"><strong>Visual Disk Analyzer</strong> — Parallel fan-out scanner, SVG category donut & Quick Wins</p>
    </td>
    <td width="50%">
      <img src="./docs/screenshots/05-smart-cleaner.png" alt="Smart System Cleaner" />
      <p align="center"><strong>Smart System Cleaner</strong> — Safe Docker, pnpm, npm, pip, uv, Homebrew & Xcode cleanup</p>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="./docs/screenshots/06-clients-remote.png" alt="Clients & Zero-Server Remote Support" width="76%" />
      <p align="center"><strong>Clients & Zero-Server Remote Support</strong> — Local SQLite CRM with 1-click RustDesk, AnyDesk, VNC, RDP & SSH launchers</p>
    </td>
  </tr>
</table>

---

## Why AffeXDesk?

Developers and indie founders juggle dozens of local repositories, zombie dev servers, hundreds of gigabytes of hidden caches (`Docker.raw`, `node_modules`, Rust `target/`, HuggingFace / MLX weights), client remote-support IDs, and local AI workflows across ten different terminal windows.

**AffeXDesk** unifies them into a single **18 MB native desktop mission control**:

### Core Modules

- **Live Hardware Telemetry & Process Control (`⌘1` / `⌘2`)**
  - Real-time CPU, RAM pressure, primary disk capacity, thermal state, and uptime ribbon across every view.
  - Developer process scanner with port detection (`lsof` / `netstat`), zombie process flagging, and safe termination with protected-PID guards.
- **Workspace & Project Hub (`⌘3`)**
  - Multi-workspace discovery across JS/TS, Rust/Tauri, Python, Go, Java, PHP, Flutter, Swift, and Docker projects.
  - Live Git branch, dirty file count, last commit, inline live URL uptime checks, and **one-click allowlisted cache cleanup** (`node_modules`, `target`, `.next`, `dist`, `.venv`, `__pycache__`) with clickable Finder links on every cache chip.
- **Visual Disk Analyzer & Smart System Cleaner (`⌘4`)**
  - Parallel multi-threaded disk breakdown with interactive SVG category donut, drill-down explorer, Quick Wins, and macOS Full Disk Mode toggle.
  - **Smart System Cleaner:** CleanMyMac-style safe cleanup for Docker Build Cache, Unused Images, `pnpm store prune`, `npm`, `pip`, `uv`, `brew cleanup --prune=all -s`, Xcode DerivedData, old app updaters, Playwright browsers, and browser HTTP caches — with per-item freed-byte reporting and a Docker safety lock: volumes are never pruned after stopped containers were pruned.
  - **Local AI Model Manager:** Scans HuggingFace, MLX-Serve, and LM Studio weights, labeling `Active`, `Unused`, and `Incomplete` artifacts with 2-step permanent delete confirmation.
- **Clients & Zero-Server Remote Support (`⌘5`)**
  - Local SQLite CRM (`clients` & `client_projects` with `ON DELETE CASCADE`) synced bidirectionally with local workspace projects.
  - One-click native URI launcher for **RustDesk**, **HopToDesk**, **AnyDesk**, **VNC**, **RDP**, and **SSH** — plus ready-to-copy client invite templates.
- **Git / Repos, Knowledge Hub & Studio DevOps (`⌘6`–`⌘8`)**
  - Local repo creation, GitHub/GitLab integration (with masked IPC tokens), local knowledge hub search, `.env` secret hygiene scanner, Docker container controls, and creative media cache inspection.
- **Tactical Lidar Boot HUD & GSAP Motion (`Three.js WebGL2 + GSAP`)**
  - Real-time WebGL2 GLSL Lidar grid + live Matrix data rain streaming your actual discovered project & client names while background scans complete (click / `ESC` to skip anytime; WebGL context fully disposed after reveal for 0% idle GPU).
- **Local AI Copilot Drawer (`⌘K`)**
  - Connects to any OpenAI-compatible local server (MLX-Serve, Ollama, LM Studio) with offline fallback actions.

---

## Security & Safety Architecture

AffeXDesk is engineered around **zero-trust local safety**:

- **Protected Path Guards:** Root OS directories, user home roots (`Desktop`, `Documents`, `Library`, `dev`, `.ssh`, `.gnupg`, `com.docker.docker`, `/opt/homebrew`), symlinks, and `.git` directories are hard-blocked from deletion.
- **Allowlisted Project Cleanup:** Project card cleanup only ever targets regenerated build/dependency folders (`node_modules`, `target`, `.next`, `dist`, `.turbo`, `.venv`, `venv`, `__pycache__`, `.pytest_cache`).
- **2-Step Permanent Delete:** Irreversible deletions require an explicit two-step confirmation dialog (defaulting focus to Cancel on each step).
- **Scoped Cleanup & Delete:** Project cache cleanup only touches folders inside registered workspaces that are real projects. Permanent delete needs a single-use ticket bound to the exact path, refuses Git repository roots, and compares protected paths case-insensitively.
- **Confirm Before Kill:** Focus Mode (Render) lists the processes first and kills only the PIDs you confirmed. Closing a process re-checks its start time, so a reused PID is never signalled.
- **Validated Settings:** The webview is not trusted. `save_settings` accepts only known keys and rejects bad values: IDE names come from an allowlist, the Sosyal Merkez and AI endpoints must be loopback (remote AI needs an explicit opt-in), GitLab must be `https`, and redirects are never followed.
- **Tokens in the OS Keychain:** GitHub and GitLab tokens live in the macOS Keychain, Windows Credential Manager or Linux Secret Service, not in SQLite. Older SQLite values are moved on first launch. The UI only ever sees `__CONFIGURED__`.
- **Per-Window Permissions:** The floating HUD window may call only `get_system_metrics`, `focus_main_window` and `set_floating_hud`; the main window gets the full command set.
- **Local SQLite Hardening:** WAL mode, versioned schema (`PRAGMA user_version`; a database from a newer version is refused), consistent backups before migrations, and `0600` permissions on the database and its `-wal`/`-shm` files.
- **Safe `git` and Uptime Checks:** Repository inspection runs `git` with fsmonitor and hooks disabled. Uptime checks refuse localhost and private-network addresses, including after redirects.
- **Strict CSP:** No remote images, `base-uri`, `form-action` and `object-src` set to `'none'`; see [tauri.conf.json](./src-tauri/tauri.conf.json).

---

## Platform Support

| Feature | macOS | Linux | Windows |
| :--- | :---: | :---: | :---: |
| Telemetry, process scan, projects, clients, Git, settings | ✅ | ✅ | ✅ |
| Disk analyzer | ✅ | ✅ | ✅ |
| Full Disk Mode (Full Disk Access) | ✅ | ❌ | ❌ |
| Smart System Cleaner | ✅ all items | ⚠️ shared items only | ⚠️ shared items only |
| Edge Equalizer (system audio detection) | ✅ | ✅ | ❌ |
| Graceful process close (SIGTERM) | ✅ | ✅ | ⚠️ falls back to kill, and says so |
| Signed installers | ❌ not yet | ❌ not yet | ❌ not yet |

Features that exist only on macOS are marked in the UI instead of being silently empty. Release builds are **unsigned**: macOS Gatekeeper and Windows SmartScreen will warn.

## Network Calls

Nothing is sent to AffeXAI or any analytics service. The app only talks to:

| Destination | When | Notes |
| :--- | :--- | :--- |
| `127.0.0.1:49157` (Sosyal Merkez MCP) | Social bridge enabled | Loopback only; token read from `~/.config/sosyal-merkez/mcp.token` (`%APPDATA%` on Windows) |
| Your AI server (default `127.0.0.1:11234`) | AI drawer / test | Loopback unless you tick "allow remote AI" |
| GitHub via the `gh` CLI | Git view | Uses your `gh` login |
| Your GitLab (`https` only) | Git view | Token from the OS keychain |
| Project live URLs | Uptime check | Public addresses only |
| Clone URLs you enter | Clone | `git clone` over `https` or SSH (`git@`) |

## Optional Modules

All of these are off until you enable them in **Settings**:

- **Sosyal Merkez bridge:** read-only dashboard of your local Sosyal Merkez MCP server.
- **Edge Equalizer:** reacts to system audio. On macOS it asks Spotify or Music for the track name (Automation permission) and the "Live Rhythm" mode uses the microphone. Audio is analysed in memory and never stored.
- **Arcade (Card Invaders):** a hidden mini-game shortcut on the sidebar footer.
- **Remote AI server:** allows an AI endpoint outside this computer; chat content is sent there.

## Knowledge Hub Data Contract

Point **Settings → Knowledge folder** at a directory that contains `exports/INDEX.md` and, optionally, `exports/_index/datasets/*.md` cards and `exports/_index/search_hub.py`. Search runs the script when present and falls back to a built-in text search over the cards.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `⌘1` – `⌘9` *(or `Alt+1`–`9`)* | Switch between Overview, Processes, Projects, Disk Analyzer, Clients, Git, Knowledge, Studio & Settings |
| `⌘K` *(or `Ctrl+K`)* | Toggle AI Copilot Drawer |
| `ESC` | Close active dialog / skip Boot HUD |

---

## Installation & Development

### Prerequisites

- **Node.js** `v20+`
- **Rust** (stable toolchain via `rustup`)
- Platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/)

### Run Locally

```bash
git clone https://github.com/hazarvolga/AffeXDesk.git
cd AffeXDesk
npm install
npm run tauri dev
```

### Build Production Bundle

```bash
npm run tauri build
```

### Verification & Test Suite

```bash
# TypeScript & React component tests (Vitest, 28 tests)
npx tsc --noEmit
npx vitest run

# Rust format, static analysis & tests (114 unit + 4 capability tests)
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

---

## Architecture Overview

```text
AffeXDesk/
├── src/                        # React 19 + TypeScript + Vite frontend
│   ├── components/             # Modular views (Overview, Processes, Projects, DiskAnalyzer,
│   │                           # SmartCleaner, Clients, Git, Knowledge, StudioDevOps, BootSplash)
│   └── lib/                    # Typed Tauri IPC bridge & formatters
├── src-tauri/src/              # Native Rust backend
│   ├── telemetry/              # Lightweight sysinfo CPU/RAM/disk/thermal collector
│   ├── processes/              # Dev process & port scanner with protected PID list
│   ├── workspace/              # Multi-stack project discovery & allowlisted cleaner
│   ├── disk_analyzer/          # Parallel fan-out disk scanner, AI model manager & safe Trash/Delete
│   ├── cleaner/                # Smart System Cleaner (Docker, pnpm, npm, pip, uv, brew, Xcode)
│   ├── clients/                # Local CRM & zero-server remote support URI launcher
│   ├── db/                     # SQLite WAL persistence, versioned schema & consistent backups
│   ├── settings_policy.rs      # Validation of every user-editable setting
│   ├── secrets.rs              # OS keychain token storage + legacy migration
│   ├── pathenv.rs, gitcmd.rs   # PATH for helper tools; hardened `git` invocations
│   └── ai_copilot/             # Local LLM drawer bridge & offline action planner
├── src-tauri/capabilities/     # Per-window command permissions (main, hud)
└── .github/workflows/          # ci.yml (3-OS CI) and release.yml (draft, unsigned bundles)
```

---

## Contributing & Security

- Contributions are welcome! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) before opening a pull request.
- To report a security vulnerability, please follow [SECURITY.md](./SECURITY.md).

## License

Released under the [MIT License](./LICENSE).
