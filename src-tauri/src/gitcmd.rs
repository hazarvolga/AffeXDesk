//! `git` invocations for repositories the user did not necessarily write: inspecting a cloned or
//! downloaded repo must not run code configured inside it (fsmonitor, hooks) or take locks.

use std::process::Command;

/// A `git` command with repository-supplied code execution switched off.
pub fn safe_git() -> Command {
    let mut cmd = Command::new("git");
    cmd.args([
        "--no-optional-locks",
        "-c",
        "core.fsmonitor=false",
        "-c",
        "core.hooksPath=/dev/null",
    ])
    .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    fn repo_with_fsmonitor_trap(tag: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("affexdesk_git_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let ok = |c: &mut Command| c.current_dir(&dir).output().expect("git").status.success();
        assert!(ok(Command::new("git").args(["init", "-q"])));
        let marker = dir.join("trap-ran");
        let script = dir.join("trap.sh");
        fs::write(
            &script,
            format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
        )
        .expect("script");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        let configured =
            ok(Command::new("git").args(["config", "core.fsmonitor", &script.to_string_lossy()]));
        assert!(configured);
        (dir, marker)
    }

    #[test]
    fn repository_fsmonitor_hook_does_not_run_through_safe_git() {
        let (dir, marker) = repo_with_fsmonitor_trap("safe");
        let status = safe_git()
            .arg("-C")
            .arg(&dir)
            .arg("status")
            .output()
            .expect("git");
        assert!(status.status.success());
        assert!(!marker.exists(), "fsmonitor command must not be executed");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_trap_does_fire_with_a_plain_git_call() {
        // Guards the test above: without the hardening the configured command really runs.
        let (dir, marker) = repo_with_fsmonitor_trap("plain");
        let _ = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .arg("status")
            .output();
        assert!(marker.exists(), "trap should fire without safe_git");
        let _ = fs::remove_dir_all(&dir);
    }
}
