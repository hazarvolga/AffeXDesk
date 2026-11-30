//! Validation of user-editable settings. The webview is not trusted: every value that later
//! drives a network call, a file read or a program launch is checked here before it is stored.

use std::collections::HashMap;

/// Keys the settings screen may write. Anything else sent by the webview is ignored.
pub const EDITABLE_KEYS: [&str; 13] = [
    "default_ide",
    "refresh_interval_secs",
    "module_social_bridge",
    "social_mcp_url",
    "scrapling_dir",
    "github_token",
    "gitlab_url",
    "gitlab_token",
    "ai_base_url",
    "ai_model",
    "ai_allow_remote",
    "module_arcade",
    "module_equalizer",
];

const MAX_TOKEN_LEN: usize = 512;
const MAX_MODEL_LEN: usize = 200;
const MAX_PATH_LEN: usize = 1024;

fn has_control_or_space(value: &str) -> bool {
    value.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn is_loopback_host(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1")
}

/// Parses an http(s) URL that carries no credentials, query or fragment.
fn parse_plain_url(value: &str, https_only: bool) -> Result<reqwest::Url, String> {
    if has_control_or_space(value) {
        return Err("invalid_url".to_string());
    }
    let url = reqwest::Url::parse(value).map_err(|_| "invalid_url".to_string())?;
    let scheme_ok = match url.scheme() {
        "https" => true,
        "http" => !https_only,
        _ => false,
    };
    if !scheme_ok
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("invalid_url".to_string());
    }
    Ok(url)
}

fn loopback_url(value: &str) -> Result<String, String> {
    let url = parse_plain_url(value, false)?;
    if !is_loopback_host(url.host_str().unwrap_or("")) {
        return Err("loopback_only".to_string());
    }
    Ok(value.to_string())
}

fn token(value: &str) -> Result<String, String> {
    if value.len() > MAX_TOKEN_LEN || has_control_or_space(value) {
        return Err("invalid_token".to_string());
    }
    Ok(value.to_string())
}

/// Validates one setting and returns the value to store (trimmed/normalised).
/// `ai_base_url` is checked here as loopback-only; `sanitize_settings` relaxes it when the
/// user explicitly opted into a remote AI endpoint.
pub fn validate_setting(key: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    match key {
        "default_ide" => {
            if value.is_empty() {
                Ok(String::new())
            } else if crate::opener::is_safe_ide_name(value) {
                Ok(value.to_ascii_lowercase())
            } else {
                Err("unknown_ide".to_string())
            }
        }
        "refresh_interval_secs" => match value.parse::<u32>() {
            Ok(n) if (1..=3600).contains(&n) => Ok(n.to_string()),
            _ => Err("invalid_interval".to_string()),
        },
        "module_social_bridge" | "ai_allow_remote" | "module_arcade" | "module_equalizer" => {
            match value {
                "true" | "false" => Ok(value.to_string()),
                _ => Err("invalid_boolean".to_string()),
            }
        }
        "social_mcp_url" | "ai_base_url" => {
            if value.is_empty() {
                Ok(String::new())
            } else {
                loopback_url(value)
            }
        }
        "gitlab_url" => {
            if value.is_empty() {
                return Ok(String::new());
            }
            let url = parse_plain_url(value, true)?;
            Ok(url.as_str().trim_end_matches('/').to_string())
        }
        "github_token" | "gitlab_token" => token(value),
        "scrapling_dir" => {
            if value.is_empty() {
                return Ok(String::new());
            }
            let path = std::path::Path::new(value);
            let has_parent_ref = path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir));
            if value.len() > MAX_PATH_LEN
                || value.chars().any(char::is_control)
                || !path.is_absolute()
                || has_parent_ref
            {
                return Err("invalid_path".to_string());
            }
            Ok(value.to_string())
        }
        "ai_model" => {
            if value.len() > MAX_MODEL_LEN || value.chars().any(char::is_control) {
                Err("invalid_model".to_string())
            } else {
                Ok(value.to_string())
            }
        }
        _ => Err("unknown_key".to_string()),
    }
}

/// Validates a whole settings map. Unknown keys are dropped; one invalid value rejects all.
pub fn sanitize_settings(input: &HashMap<String, String>) -> Result<Vec<(String, String)>, String> {
    let remote_ai = input
        .get("ai_allow_remote")
        .map(|v| v.trim() == "true")
        .unwrap_or(false);

    let mut out = Vec::new();
    for key in EDITABLE_KEYS {
        let Some(raw) = input.get(key) else { continue };
        let checked = if key == "ai_base_url" && remote_ai {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Ok(String::new())
            } else {
                parse_plain_url(trimmed, false).map(|_| trimmed.to_string())
            }
        } else {
            validate_setting(key, raw)
        };
        let value = checked.map_err(|reason| format!("invalid_setting:{key}:{reason}"))?;
        out.push((key.to_string(), value));
    }
    Ok(out)
}

/// Returns `base` with validated `trial` values laid over it, without touching storage. Used by
/// "test connection" so unsaved form values can be tried before the user commits them.
pub fn with_trial_values(
    base: &HashMap<String, String>,
    trial: &HashMap<String, String>,
) -> Result<HashMap<String, String>, String> {
    let mut merged = base.clone();
    // Token placeholders never reach here: tokens are not part of the connection tests.
    for (key, value) in sanitize_settings(trial)? {
        merged.insert(key, value);
    }
    Ok(merged)
}

/// Runtime guard for the Sosyal Merkez bridge endpoint (loopback only), independent of what
/// an older database row may contain.
pub fn is_allowed_social_endpoint(url: &str) -> bool {
    loopback_url(url.trim()).is_ok()
}

/// Runtime guard for the AI endpoint: loopback, or any http(s) host when `allow_remote`.
pub fn is_allowed_ai_endpoint(url: &str, allow_remote: bool) -> bool {
    let url = url.trim();
    if allow_remote {
        parse_plain_url(url, false).is_ok()
    } else {
        loopback_url(url).is_ok()
    }
}

/// Runtime guard for the GitLab base URL: https, no credentials/query/fragment.
pub fn is_allowed_gitlab_base(url: &str) -> bool {
    parse_plain_url(url.trim(), true).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(key: &str, value: &str) -> String {
        validate_setting(key, value).unwrap_or_else(|e| panic!("{key}={value:?} rejected: {e}"))
    }

    fn rejected(key: &str, value: &str) {
        assert!(
            validate_setting(key, value).is_err(),
            "{key}={value:?} must be rejected"
        );
    }

    #[test]
    fn ide_must_be_on_the_allowlist() {
        assert_eq!(ok("default_ide", " Code "), "code");
        assert_eq!(ok("default_ide", ""), "");
        rejected("default_ide", "python3");
        rejected("default_ide", "/bin/sh");
    }

    #[test]
    fn refresh_interval_is_a_bounded_integer() {
        assert_eq!(ok("refresh_interval_secs", "5"), "5");
        rejected("refresh_interval_secs", "0");
        rejected("refresh_interval_secs", "-3");
        rejected("refresh_interval_secs", "99999");
        rejected("refresh_interval_secs", "abc");
    }

    #[test]
    fn arcade_and_equalizer_switches_are_booleans() {
        assert_eq!(ok("module_arcade", "true"), "true");
        assert_eq!(ok("module_equalizer", "false"), "false");
        rejected("module_arcade", "1");
        rejected("module_equalizer", "on");
    }

    #[test]
    fn module_flag_is_a_boolean() {
        assert_eq!(ok("module_social_bridge", "true"), "true");
        assert_eq!(ok("module_social_bridge", "false"), "false");
        rejected("module_social_bridge", "yes");
    }

    #[test]
    fn social_bridge_url_must_be_loopback() {
        assert_eq!(
            ok("social_mcp_url", "http://127.0.0.1:49157/mcp"),
            "http://127.0.0.1:49157/mcp"
        );
        ok("social_mcp_url", "http://localhost:49157/mcp");
        ok("social_mcp_url", "http://[::1]:49157/mcp");
        assert_eq!(ok("social_mcp_url", ""), "");
        rejected("social_mcp_url", "http://evil.example.com/mcp");
        rejected("social_mcp_url", "http://127.0.0.1.evil.com/mcp");
        rejected("social_mcp_url", "http://user:pw@127.0.0.1/mcp");
        rejected("social_mcp_url", "file:///etc/passwd");
        rejected("social_mcp_url", "http://127.0.0.1/ mcp");
    }

    #[test]
    fn ai_url_is_loopback_unless_remote_was_allowed() {
        ok("ai_base_url", "http://127.0.0.1:11234/v1");
        rejected("ai_base_url", "http://192.168.1.20:11434/v1");
        rejected("ai_base_url", "ftp://127.0.0.1/v1");
    }

    #[test]
    fn remote_ai_needs_the_explicit_flag() {
        let mut map = HashMap::new();
        map.insert(
            "ai_base_url".to_string(),
            "http://192.168.1.20:11434/v1".to_string(),
        );
        assert!(sanitize_settings(&map).is_err());
        map.insert("ai_allow_remote".to_string(), "true".to_string());
        let out = sanitize_settings(&map).expect("remote allowed with the flag");
        assert!(out
            .iter()
            .any(|(k, v)| k == "ai_base_url" && v.contains("192.168.1.20")));
    }

    #[test]
    fn gitlab_url_must_be_https_without_credentials() {
        assert_eq!(
            ok("gitlab_url", "https://gitlab.com/"),
            "https://gitlab.com"
        );
        ok("gitlab_url", "https://git.example.org");
        rejected("gitlab_url", "http://gitlab.com");
        rejected("gitlab_url", "https://user:pw@gitlab.com");
        rejected("gitlab_url", "https://gitlab.com/?x=1");
        rejected("gitlab_url", "javascript:alert(1)");
    }

    #[test]
    fn tokens_reject_whitespace_control_and_huge_values() {
        assert_eq!(ok("github_token", " ghp_abc123 "), "ghp_abc123");
        rejected("github_token", "ghp abc");
        rejected("gitlab_token", "tok\nen");
        rejected("gitlab_token", &"a".repeat(600));
    }

    #[test]
    fn scrapling_dir_must_be_an_absolute_path_without_traversal() {
        ok("scrapling_dir", "/Users/x/dev/lab/scrapling/exports");
        assert_eq!(ok("scrapling_dir", ""), "");
        rejected("scrapling_dir", "relative/dir");
        rejected("scrapling_dir", "/Users/x/../../etc");
        rejected("scrapling_dir", "/Users/x/\u{0}evil");
    }

    #[test]
    fn model_name_is_short_and_printable() {
        ok(
            "ai_model",
            "mlx-community/Qwen3-Coder-30B-A3B-Instruct-4bit",
        );
        rejected("ai_model", "bad\nname");
        rejected("ai_model", &"m".repeat(300));
    }

    #[test]
    fn unknown_keys_are_dropped_and_token_path_is_not_editable() {
        let mut map = HashMap::new();
        map.insert(
            "social_mcp_token_path".to_string(),
            "/etc/passwd".to_string(),
        );
        map.insert("floating_hud_enabled".to_string(), "true".to_string());
        map.insert("default_ide".to_string(), "cursor".to_string());
        let out = sanitize_settings(&map).expect("sanitize");
        assert_eq!(out, vec![("default_ide".to_string(), "cursor".to_string())]);
    }

    #[test]
    fn one_invalid_value_rejects_the_whole_save() {
        let mut map = HashMap::new();
        map.insert("default_ide".to_string(), "cursor".to_string());
        map.insert(
            "social_mcp_url".to_string(),
            "http://evil.example.com".to_string(),
        );
        assert!(sanitize_settings(&map).is_err());
    }

    #[test]
    fn runtime_guards_match_the_save_time_rules() {
        assert!(is_allowed_social_endpoint("http://127.0.0.1:49157/mcp"));
        assert!(!is_allowed_social_endpoint("http://169.254.169.254/mcp"));
        assert!(is_allowed_ai_endpoint("http://localhost:11434/v1", false));
        assert!(!is_allowed_ai_endpoint("http://10.0.0.5:11434/v1", false));
        assert!(is_allowed_ai_endpoint("http://10.0.0.5:11434/v1", true));
        assert!(!is_allowed_ai_endpoint("file:///etc/passwd", true));
        assert!(is_allowed_gitlab_base("https://gitlab.com"));
        assert!(!is_allowed_gitlab_base("http://gitlab.com"));
        assert!(!is_allowed_gitlab_base("https://u:p@gitlab.com"));
    }

    #[test]
    fn trial_values_overlay_the_stored_ones_without_changing_them() {
        let mut stored = HashMap::new();
        stored.insert(
            "ai_base_url".to_string(),
            "http://127.0.0.1:11234/v1".to_string(),
        );
        stored.insert("ai_model".to_string(), "saved-model".to_string());
        let mut trial = HashMap::new();
        trial.insert(
            "ai_base_url".to_string(),
            "http://localhost:11434/v1".to_string(),
        );
        trial.insert("unknown".to_string(), "x".to_string());

        let merged = with_trial_values(&stored, &trial).expect("merge");

        assert_eq!(merged["ai_base_url"], "http://localhost:11434/v1");
        assert_eq!(merged["ai_model"], "saved-model");
        assert!(!merged.contains_key("unknown"));
        assert_eq!(stored["ai_base_url"], "http://127.0.0.1:11234/v1");
    }

    #[test]
    fn invalid_trial_values_are_rejected() {
        let mut trial = HashMap::new();
        trial.insert(
            "social_mcp_url".to_string(),
            "http://evil.example.com".to_string(),
        );
        assert!(with_trial_values(&HashMap::new(), &trial).is_err());
    }
}
