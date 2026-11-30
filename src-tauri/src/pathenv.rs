//! `PATH` for helper programs. A GUI app started from Finder or the Start menu does not inherit
//! the shell's `PATH`, so tools such as `docker`, `git`, `pnpm` or `ffprobe` would not be found.

use std::path::{Path, PathBuf};

/// Directories to try before the inherited `PATH`, for the given platform.
fn extra_dirs(home: Option<&Path>, macos: bool, windows: bool) -> Vec<PathBuf> {
    let mut extra: Vec<PathBuf> = Vec::new();

    if let Some(home) = home {
        let user_dirs: Vec<&str> = if macos {
            vec![
                "Library/pnpm/bin",
                "Library/pnpm",
                ".local/bin",
                ".cargo/bin",
                ".volta/bin",
                ".fnm/current/bin",
                ".asdf/shims",
                ".mise/shims",
            ]
        } else if windows {
            vec![".local/bin", ".cargo/bin", ".volta/bin"]
        } else {
            vec![
                ".local/share/pnpm",
                ".local/bin",
                ".cargo/bin",
                ".volta/bin",
                ".fnm/current/bin",
                ".asdf/shims",
                ".mise/shims",
            ]
        };
        extra.extend(user_dirs.into_iter().map(|d| home.join(d)));
    }

    if macos {
        extra
            .extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"].map(PathBuf::from));
    } else if !windows {
        extra.extend(["/usr/local/bin", "/usr/bin", "/bin"].map(PathBuf::from));
    }
    extra
}

fn build(current: &str, extra: &[PathBuf], sep: &str) -> String {
    let mut parts: Vec<String> = extra
        .iter()
        .filter_map(|p| p.to_str().map(str::to_string))
        .collect();
    if !current.is_empty() {
        parts.push(current.to_string());
    }
    parts.join(sep)
}

pub fn extended_path_env() -> String {
    let current = std::env::var("PATH").unwrap_or_default();
    let windows = cfg!(target_os = "windows");
    let sep = if windows { ";" } else { ":" };
    build(
        &current,
        &extra_dirs(
            dirs::home_dir().as_deref(),
            cfg!(target_os = "macos"),
            windows,
        ),
        sep,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_gets_homebrew_and_user_tool_dirs_before_the_inherited_path() {
        let home = Path::new("/Users/dev");
        let value = build(
            "/usr/bin:/custom",
            &extra_dirs(Some(home), true, false),
            ":",
        );
        assert!(value.starts_with("/Users/dev/Library/pnpm/bin:"));
        assert!(value.contains(":/opt/homebrew/bin:"));
        assert!(value.ends_with(":/usr/bin:/custom"));
    }

    #[test]
    fn windows_adds_no_unix_directories() {
        let value = build(
            "C:\\Windows",
            &extra_dirs(Some(Path::new("C:\\Users\\dev")), false, true),
            ";",
        );
        assert!(!value.contains("/usr/bin"));
        assert!(!value.contains("/opt/homebrew"));
        assert!(value.ends_with(";C:\\Windows"));
    }

    #[test]
    fn linux_does_not_get_homebrew() {
        let value = build("", &extra_dirs(None, false, false), ":");
        assert_eq!(value, "/usr/local/bin:/usr/bin:/bin");
    }
}
