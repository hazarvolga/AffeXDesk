# Contributing to AffeXDesk

Thank you for considering contributing to **AffeXDesk**! We welcome bug reports, feature proposals, documentation improvements, and pull requests.

## Core Principles

1. **Cross-Platform & Zero Hardcoding:** Never hardcode personal paths, usernames, hostnames, or OS-specific assumptions without proper `cfg!(target_os = ...)` handling.
2. **Safety First:** Any file-deletion, process-termination, or Docker/package-manager cleanup code must enforce strict allowlists, symlink checks, and confirmation dialogs.
3. **Privacy by Default:** Never introduce telemetry, external analytics, or plaintext secret logging. Keep credentials masked across the IPC boundary.

## Adding a Tauri Command

A new command must be wired in four places, and a test fails if one is missed:

1. Implement it in `src-tauri/src/commands.rs` (thin wrapper; keep logic in a module and test that).
2. Register it in `generate_handler![...]` in `src-tauri/src/lib.rs`.
3. List it in the manifest in `src-tauri/build.rs`.
4. Grant it in `src-tauri/capabilities/main.json` as `allow-<command-with-dashes>`. Do **not** add it to `hud.json` unless the floating HUD truly needs it.

Then add the typed wrapper in `src/lib/api.ts` and mock it in `src/App.test.tsx`. `src-tauri/tests/capabilities.rs` checks steps 2–4.

New user-editable settings go through `src-tauri/src/settings_policy.rs`: add the key to `EDITABLE_KEYS` and a validation rule with tests. Secrets belong in the keychain (`secrets.rs`), never in SQLite.

## Development Setup

```bash
npm install
npm run tauri dev
```

## Before Opening a Pull Request

Please verify all checks pass locally:

```bash
npx tsc --noEmit
npx vitest run
cd src-tauri && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
```

## Pull Request Guidelines

- Keep PRs focused on a single feature or bug fix.
- Include unit or component tests for new backend safety rules or UI workflows. Write the failing test first.
- Features that only work on some platforms must be marked in the UI and listed in the README platform table.
- Use clear, conventional commit messages (`feat(...)`, `fix(...)`, `perf(...)`, `docs(...)`).
