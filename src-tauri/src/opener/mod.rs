use std::path::Path;
use std::process::Command;

/// Opens a local directory or file in the operating system's native file manager.
pub fn open_in_file_manager(path: &str) -> Result<(), String> {
    let target = validate_existing_path(path)?;

    // Reveal, never launch: `open x.app`, `xdg-open x.desktop` or `explorer x.exe` would run it.
    let (program, args) = reveal_command(target);
    Command::new(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("failed to open file manager for '{path}': {err}"))
}

/// Program and arguments that show `target` in the native file manager without running it.
fn reveal_command(target: &Path) -> (String, Vec<String>) {
    // A relative path such as `-a` would otherwise be parsed as an option by the opener tool.
    let shown = if target.is_relative() {
        Path::new(".").join(target)
    } else {
        target.to_path_buf()
    };
    let shown = shown.to_string_lossy().into_owned();

    #[cfg(target_os = "macos")]
    return ("open".to_owned(), vec!["-R".to_owned(), shown]);

    #[cfg(target_os = "windows")]
    return ("explorer".to_owned(), vec![format!("/select,{shown}")]);

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        // Folders open as they are; for a file, show its folder so nothing is executed.
        let folder = if Path::new(&shown).is_dir() {
            shown
        } else {
            Path::new(&shown)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| ".".to_owned())
        };
        ("xdg-open".to_owned(), vec![folder])
    }
}

/// Opens a project directory in the requested IDE (`code`, `cursor`, `antigravity`),
/// or auto-detects an available IDE, falling back to the native file manager.
pub fn open_in_ide(path: &str, ide: Option<&str>) -> Result<(), String> {
    let target = validate_existing_path(path)?;

    let candidates: Vec<&str> = match ide.map(str::trim).filter(|s| !s.is_empty()) {
        Some(requested) => {
            if !is_safe_ide_name(requested) {
                return Err(format!("invalid_ide_name: '{requested}'"));
            }
            vec![ALLOWED_IDES
                .iter()
                .copied()
                .find(|known| known.eq_ignore_ascii_case(requested.trim()))
                .unwrap_or("code")]
        }
        None => vec!["cursor", "code", "antigravity"],
    };

    for candidate in &candidates {
        if try_spawn_ide(candidate, target) {
            return Ok(());
        }
    }

    open_in_file_manager(path)
}

/// Opens an HTTP or HTTPS URL in the default system browser.
/// Rejects any non-HTTP(S) scheme for security.
pub fn open_url(url: &str) -> Result<(), String> {
    let clean_url = validate_http_url(url)?;

    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(clean_url).spawn();

    #[cfg(target_os = "windows")]
    let status = Command::new("explorer").arg(clean_url).spawn();

    #[cfg(target_os = "linux")]
    let status = Command::new("xdg-open").arg(clean_url).spawn();

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    let status: std::io::Result<std::process::Child> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "unsupported operating system",
    ));

    status
        .map(|_| ())
        .map_err(|err| format!("failed to open url '{clean_url}': {err}"))
}

/// Prompts the user with a native OS folder picker dialog.
/// Returns `Ok(None)` if the user cancels the dialog.
pub fn pick_directory() -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("osascript")
            .args([
                "-e",
                r#"POSIX path of (choose folder with prompt "Select workspace directory")"#,
            ])
            .output()
            .map_err(|err| format!("osascript failed: {err}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("-128") || stderr.to_lowercase().contains("cancel") {
                return Ok(None);
            }
            return Err(format!("folder picker error: {}", stderr.trim()));
        }

        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if selected.is_empty() {
            return Ok(None);
        }
        let normalized = selected.trim_end_matches('/');
        if normalized.is_empty() {
            Ok(Some("/".to_string()))
        } else {
            Ok(Some(normalized.to_string()))
        }
    }

    #[cfg(target_os = "linux")]
    {
        let output = Command::new("zenity")
            .args([
                "--file-selection",
                "--directory",
                "--title=Select workspace directory",
            ])
            .output()
            .map_err(|err| format!("zenity failed: {err}"))?;

        if !output.status.success() {
            // Exit code 1 means user cancelled the dialog.
            if output.status.code() == Some(1) {
                return Ok(None);
            }
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("folder picker error: {}", stderr.trim()));
        }

        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if selected.is_empty() {
            Ok(None)
        } else {
            Ok(Some(selected))
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = concat!(
            "Add-Type -AssemblyName System.Windows.Forms; ",
            "$d = New-Object System.Windows.Forms.FolderBrowserDialog; ",
            "$d.Description = 'Select workspace directory'; ",
            "if ($d.ShowDialog() -eq 'OK') { Write-Output $d.SelectedPath }"
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .map_err(|err| format!("powershell failed: {err}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("folder picker error: {}", stderr.trim()));
        }

        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if selected.is_empty() {
            Ok(None)
        } else {
            Ok(Some(selected))
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err("unsupported operating system".to_string())
    }
}

fn validate_existing_path(path: &str) -> Result<&Path, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("invalid_path: empty path".to_string());
    }
    let p = Path::new(trimmed);
    if !p.exists() {
        return Err(format!("path_not_found: '{trimmed}'"));
    }
    Ok(p)
}

fn validate_http_url(url: &str) -> Result<&str, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("invalid_url_scheme: empty url".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!(
            "invalid_url_scheme: control or whitespace in '{trimmed}'"
        ));
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        Ok(trimmed)
    } else {
        Err(format!(
            "invalid_url_scheme: only http:// and https:// are allowed ('{trimmed}')"
        ))
    }
}

/// The only programs `open_in_ide` may start. A letters-and-digits check is not enough:
/// `python3`, `bash` or `rm` pass it and would run on the project path.
const ALLOWED_IDES: [&str; 3] = ["cursor", "code", "antigravity"];

pub(crate) fn is_safe_ide_name(name: &str) -> bool {
    ALLOWED_IDES.contains(&name.trim().to_ascii_lowercase().as_str())
}

fn try_spawn_ide(ide: &str, target: &Path) -> bool {
    if Command::new(ide).arg(target).spawn().is_ok() {
        return true;
    }

    #[cfg(target_os = "macos")]
    {
        let app_name = match ide.to_lowercase().as_str() {
            "code" => Some("Visual Studio Code"),
            "cursor" => Some("Cursor"),
            "antigravity" => Some("Antigravity"),
            _ => None,
        };
        if let Some(app) = app_name {
            if Command::new("open")
                .args(["-a", app])
                .arg(target)
                .spawn()
                .is_ok()
            {
                return true;
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_http_url_allows_http_and_https_only() {
        assert_eq!(
            validate_http_url("https://affexai.com"),
            Ok("https://affexai.com")
        );
        assert_eq!(
            validate_http_url("http://localhost:3000"),
            Ok("http://localhost:3000")
        );
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("javascript:alert(1)").is_err());
        assert!(open_url("ftp://example.com").is_err());
        assert!(open_url("https://example.com\nrm -rf /").is_err());
        assert!(open_url("").is_err());
    }

    #[test]
    fn test_open_rejects_missing_path() {
        let missing = "/nonexistent_affexdesk_path_123456789";
        assert!(open_in_file_manager(missing).is_err());
        assert!(open_in_ide(missing, Some("code")).is_err());
    }

    #[test]
    fn test_ide_name_validation() {
        assert!(is_safe_ide_name("code"));
        assert!(is_safe_ide_name("cursor"));
        assert!(is_safe_ide_name("antigravity"));
        assert!(!is_safe_ide_name("code; rm -rf /"));
        assert!(!is_safe_ide_name("../bin/sh"));
    }

    #[test]
    fn test_ide_name_is_an_allowlist_not_a_character_check() {
        // These pass a letters-and-digits check but would run an arbitrary program on a file.
        for program in [
            "python3",
            "bash",
            "sh",
            "rm",
            "unlink",
            "node",
            "open",
            "osascript",
        ] {
            assert!(
                !is_safe_ide_name(program),
                "{program} must not be accepted as an IDE"
            );
        }
        assert!(is_safe_ide_name("Cursor"), "matching is case-insensitive");
        assert!(is_safe_ide_name(" code "), "surrounding spaces are ignored");
    }

    #[test]
    fn test_file_manager_only_reveals_and_never_launches_the_target() {
        let (program, args) = reveal_command(Path::new("/tmp/Evil.app"));
        #[cfg(target_os = "macos")]
        {
            assert_eq!(program, "open");
            assert_eq!(
                args.first().map(String::as_str),
                Some("-R"),
                "must reveal, not run the app"
            );
        }
        #[cfg(target_os = "linux")]
        {
            assert_eq!(program, "xdg-open");
            // Opening the parent folder shows the file without executing it.
            assert_eq!(args, vec!["/tmp".to_owned()]);
        }
        #[cfg(target_os = "windows")]
        {
            assert_eq!(program, "explorer");
            assert!(args[0].starts_with("/select,"));
        }
        // A path that starts with a dash must not be read as an option.
        let (_, dash_args) = reveal_command(Path::new("-a"));
        assert!(
            !dash_args.iter().any(|a| a == "-a"),
            "option injection: {dash_args:?}"
        );
    }
}
