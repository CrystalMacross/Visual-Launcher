//! Keeps secrets out of logs: tokens are replaced before anything is written or shown.

use std::sync::OnceLock;

use regex_lite::Regex;

const MASK: &str = "[entfernt]";

/// Replaces every occurrence of the given secrets.
pub fn redact(text: &str, secrets: &[&str]) -> String {
    let mut out = text.to_owned();
    for secret in secrets {
        if secret.len() >= 8 {
            out = out.replace(secret, MASK);
        }
    }
    redact_patterns(&out)
}

/// Replaces things that look like tokens even if we do not know them: JWTs (Minecraft and Xbox tokens),
/// Microsoft tokens and codes, and the values of `--accessToken`-style arguments.
pub fn redact_patterns(text: &str) -> String {
    static PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
    let patterns = PATTERNS.get_or_init(|| {
        [
            // JSON Web Tokens
            r"eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{4,}",
            // Microsoft access/refresh tokens and authorization codes
            r"\b(?:EwA|EwB|EwC|M\.C\d|M\.R\d)[A-Za-z0-9_\-!*.$=+/]{20,}",
            // `--accessToken X`, `accessToken=X`, `"access_token":"X"`, `Bearer X`
            r#"(?i)((?:access_?token|refresh_?token|session|code|bearer)["']?\s*[:= ]\s*["']?)[A-Za-z0-9_\-.!*$=+/]{16,}"#,
        ]
        .iter()
        .map(|p| Regex::new(p).expect("valid pattern"))
        .collect()
    });
    let mut out = text.to_owned();
    for (i, re) in patterns.iter().enumerate() {
        out = if i == 2 {
            re.replace_all(&out, format!("${{1}}{MASK}")).into_owned()
        } else {
            re.replace_all(&out, MASK).into_owned()
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_secrets() {
        assert_eq!(redact("token abcdefgh123 end", &["abcdefgh123"]), "token [entfernt] end");
        // too short to be a secret: left alone so that we do not mangle normal text
        assert_eq!(redact("abc", &["abc"]), "abc");
    }

    #[test]
    fn token_patterns() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert_eq!(redact_patterns(&format!("x {jwt} y")), "x [entfernt] y");
        assert_eq!(
            redact_patterns("--accessToken 0123456789abcdefABCDEF --version 1.21.11"),
            "--accessToken [entfernt] --version 1.21.11"
        );
        assert_eq!(
            redact_patterns(r#"{"access_token":"abcdefghijklmnopqrstuvwxyz"}"#),
            r#"{"access_token":"[entfernt]"}"#
        );
        assert_eq!(redact_patterns("Authorization: Bearer abcdefghijklmnopqrstu"), "Authorization: Bearer [entfernt]");
        assert!(!redact_patterns("refresh M.C5_BAY.0.U.-Abcdefghijklmnopqrstuvwxyz").contains("Abcdefghijklmnop"));
        let normal = "[12:00:00] [Render thread/INFO]: Setting user: Steve";
        assert_eq!(redact_patterns(normal), normal);
    }
}
