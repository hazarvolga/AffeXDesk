# Changelog

All notable changes to **AffeXDesk** are documented in this file.

## [Unreleased]

### Added
- **Settings validation:** `save_settings` accepts only known keys and validates every value (IDE allowlist, loopback-only Sosyal Merkez and AI endpoints, `https` GitLab, token length and character rules). A single invalid value rejects the whole save.
- **OS keychain token storage:** GitHub and GitLab tokens are stored in the macOS Keychain, Windows Credential Manager or Linux Secret Service. Tokens found in SQLite are migrated on first launch.
- **Per-window permissions:** an app command manifest and separate `main` and `hud` capabilities. The floating HUD can call three commands only. `tests/capabilities.rs` keeps the manifest, the handler list and the capabilities in sync.
- **Focus Mode preview:** Render Mode lists the processes it would close and kills only the PIDs the user confirmed.
- **Single-use delete tickets:** permanent delete asks the backend for a ticket bound to the exact path, then needs a second confirmation that unlocks after a short delay.
- **Opt-in modules:** `module_equalizer`, `module_arcade` and `ai_allow_remote` settings. Edge Equalizer and Arcade are off by default.
- **Platform markers:** features that only work on macOS are marked in the UI; Windows reports that graceful close is unavailable instead of failing.
- **Packaging:** `icon.ico`, `icon.icns`, macOS `Info.plist` usage descriptions (microphone, Apple Events) and a draft, unsigned release workflow.
- **Docs:** platform support table, network call list, optional modules, Knowledge Hub data contract, and this changelog section.

### Changed
- Project cache cleanup is limited to real projects inside registered workspaces.
- Protected-path checks cover Linux and Windows roots and compare case-insensitively; Git repository roots cannot be deleted.
- Process close re-verifies the process start time, so a reused PID is never signalled. The group-close dialog lists every PID.
- Uptime checks refuse localhost and private-network targets, including through redirects. Results are matched by project path and hidden once the URL changes.
- Cleaner commands drain stdout and stderr while running (no deadlock on large output). A failed size measurement is reported as "unknown", not "0 B". pnpm measures only its store.
- Docker volumes cannot be pruned after stopped containers were pruned, even in a later run.
- SQLite: files are created `0600` (including `-wal` and `-shm`), a database from a newer version is refused, and backups use `VACUUM INTO` so WAL content is included.
- Repository inspection runs `git` with fsmonitor and hooks disabled. `.env.local` or `.env.*` no longer count as ignoring `.env`; both scanners share one rule.
- HTTP clients no longer follow redirects. CSP drops remote images and sets `base-uri`, `form-action` and `object-src` to `'none'`.
- Polling skips a request while one is in flight, pauses while the window is hidden, and applies only the newest result. Toasts are a queue. Failed saves keep what the user typed. Test-connection buttons no longer persist unsaved settings.
- CI: complete Linux packages, `cargo fmt --check`, `--locked`, `vitest run`. The four copies of the helper `PATH` code are one module.

### Fixed
- `open_in_ide` no longer runs arbitrary program names; "show in file manager" reveals instead of launching the path.
- The project detail page looked up uptime by URL while results were stored by path.
- Clicking the sidebar footer's equalizer button was nested inside another button.
- Audio detection no longer stacks slow player queries; denied Automation or microphone permission is reported.

### Known gaps
- Release bundles are unsigned and not notarized.
- Windows and Linux builds are verified by CI only; the app was not exercised by hand there.
- Smart System Cleaner items other than npm, pnpm, pip and Docker are macOS only.

## [0.1.0] - 2026-11-27

Initial public open-source release of **AffeXDesk — Developer & Founder Mission Control** (Tauri 2 + Rust + React 19 + TypeScript + Three.js WebGL2 + GSAP + SQLite).

### Added
- **Mission Control Overview & Live Telemetry (`⌘1` / `⌘2`):** Real-time CPU, RAM pressure, primary disk capacity, thermal status, dev process/port scanner (`lsof` / `netstat`), zombie process detection, and safe process termination with protected PID guards.
- **Always-On-Top Floating Desktop Telemetry HUD:** Draggable `980×40` frameless system telemetry bar (`CPU · RAM · DISK · THERMAL`) with top-center default placement, Space-wide visibility, and persistent SQLite toggle.
- **Project Radar & Project Detail Cockpit (`⌘3`):**
  - Multi-stack workspace scanner (JS/TS, Rust/Tauri, Python, Go, Java, PHP, Flutter, Swift, Docker) with Git status, live URL uptime checks, and clickable Finder links on every allowlisted cache chip.
  - Dedicated **Project Detail Page** with 0–100 DevOps/WebDev health score, platform detection (GitHub, GitLab, Vercel, Docker, Tauri), recent 5 commits, dirty file list, and 1-click non-overwriting starter templates (`.gitignore`, `.env.example`, `README.md`, `.github/workflows/ci.yml`).
  - **Customizable DevOps Rule Library Editor:** Toggle any of the 12 built-in rules ON/OFF and add/delete custom `file_exists`, `file_contains`, or `file_absent` rules persisted in local SQLite.
- **Visual Disk Analyzer & Smart System Cleaner (`⌘4`):**
  - Parallel multi-threaded disk breakdown (`~/Library`, `~/dev`, `~/.cache` fan-out), interactive SVG category donut, drill-down explorer, Quick Wins, and macOS Full Disk Mode toggle.
  - **Smart System Cleaner:** Safe cleanup for Docker Build Cache, Unused Images, `pnpm store prune`, `npm`, `pip`, `uv`, `brew cleanup --prune=all -s`, Xcode DerivedData, old app updaters, Playwright browsers, and browser caches — with per-item freed-byte proof and Docker container/volume mutual-exclusion lock.
  - **Local AI Model Manager:** Collapsible panel scanning HuggingFace, MLX-Serve, and LM Studio weights (`Active`, `Unused`, `Incomplete`) with 2-step permanent delete confirmation.
- **Clients & Zero-Server Remote Support (`⌘5`):** Local SQLite CRM synced bidirectionally with workspace projects, plus 1-click native URI launchers for RustDesk, HopToDesk, AnyDesk, VNC, RDP, and SSH.
- **Spaceship Tactical Lidar Boot HUD & GSAP Motion:** WebGL2 GLSL Lidar grid + high-speed real-data Matrix Rain streaming live discovered project/client names while background scans finish, followed by 3D-perspective GSAP card choreography.
- **Open-Source Hardening & Documentation:** 55 Rust unit tests (`0` clippy warnings), 11 Vitest component tests, 3-OS GitHub Actions CI, SQLite WAL + schema versioning + `0600` permissions, masked IPC tokens, bilingual `README.md` / `README.tr.md`, 6 Retina showcase screenshots, `CONTRIBUTING.md`, `SECURITY.md`, and issue/PR templates.
