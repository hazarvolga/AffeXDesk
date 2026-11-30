# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :---: |
| `main` (development) | ✅ |
| Latest tagged release | ✅ |
| Older releases | ❌ |

Release bundles are not yet code-signed.

## Reporting a Vulnerability

If you discover a security issue (for example, path traversal in file cleanup, command injection in URI/CLI launchers, or credential exposure across IPC), **please do not open a public GitHub issue**.

Instead, please report it privately via GitHub Security Advisories on the repository (`Security` → `Report a vulnerability`) with:

- A clear description of the vulnerability and affected file/function
- Minimal reproduction steps
- Potential impact and any suggested remediation

## What to expect

- Acknowledgement within **5 business days**.
- A first assessment (confirmed, needs more detail, or not a vulnerability) within **14 days**.
- A fix or a mitigation plan for confirmed issues, coordinated with you before public disclosure. Credit is given unless you prefer otherwise.

## Scope

In scope: path handling in cleanup and delete, process control, the Tauri command surface and per-window permissions, settings validation, token storage, outbound requests (uptime, AI, Sosyal Merkez, GitLab) and the `git` / helper-tool invocations.

Out of scope: issues that need an attacker who already controls your user account, and unsigned-installer warnings (known).
