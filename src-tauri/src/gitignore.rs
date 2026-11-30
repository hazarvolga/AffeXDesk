//! One `.gitignore` rule for "is `.env` ignored?", shared by the DevOps hygiene scan and the
//! workspace audit so both report the same answer.

/// Glob match for a single path component supporting `*` and `?`.
fn glob_matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// True when a root `.gitignore` with this content ignores a file named `.env`.
/// Later lines win, so `!.env` re-includes it. `.env.local` or `.env.*` do not cover `.env`.
pub fn gitignore_covers_env(content: &str) -> bool {
    let mut ignored = false;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (negated, pattern) = match line.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, line),
        };
        // A trailing slash means "directories only"; `.env` is a file.
        if pattern.ends_with('/') {
            continue;
        }
        let pattern = pattern.trim_start_matches('/');
        let pattern = pattern.strip_prefix("**/").unwrap_or(pattern);
        if pattern.contains('/') {
            continue;
        }
        if glob_matches(pattern, ".env") {
            ignored = !negated;
        }
    }
    ignored
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_wildcard_rules_cover_env() {
        for rule in [".env", "/.env", ".env*", "*.env", "**/.env", ".e?v", "*"] {
            assert!(gitignore_covers_env(rule), "{rule} should cover .env");
        }
    }

    #[test]
    fn rules_for_other_files_do_not_cover_env() {
        for rule in [
            ".env.local",
            ".env.*",
            ".env/",
            "# .env",
            "env",
            "src/.env",
            "",
        ] {
            assert!(!gitignore_covers_env(rule), "{rule:?} must not cover .env");
        }
    }

    #[test]
    fn a_later_negation_reincludes_env() {
        assert!(!gitignore_covers_env(".env\n!.env\n"));
        assert!(gitignore_covers_env("!.env\n.env\n"));
        assert!(gitignore_covers_env(".env\n.env.*\n!.env.example\n"));
    }
}
