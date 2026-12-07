//! The `rules` of Mojang's version files: which libraries and arguments apply to this computer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub action: RuleAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<OsRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<BTreeMap<String, bool>>,
}

/// The computer the game runs on, in the words of Mojang's rules.
#[derive(Clone, Debug)]
pub struct Environment {
    /// `windows`, `osx` or `linux`.
    pub os: &'static str,
    pub os_version: String,
    /// `x86_64`, `x86` (32 bit), `arm64` or `arm`.
    pub arch: &'static str,
    /// Launcher features such as `has_custom_resolution` or `is_quick_play_multiplayer`.
    pub features: BTreeMap<String, bool>,
}

impl Environment {
    pub fn current() -> Self {
        let os = if cfg!(windows) {
            "windows"
        } else if cfg!(target_os = "macos") {
            "osx"
        } else {
            "linux"
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x86_64",
            "x86" => "x86",
            "aarch64" => "arm64",
            "arm" => "arm",
            other => other,
        };
        Self { os, os_version: sysinfo::System::os_version().unwrap_or_default(), arch, features: BTreeMap::new() }
    }

    pub fn with_feature(mut self, name: &str, on: bool) -> Self {
        self.features.insert(name.to_owned(), on);
        self
    }

    pub fn is_arm64(&self) -> bool {
        self.arch == "arm64"
    }
}

impl Rule {
    fn matches(&self, env: &Environment) -> bool {
        if let Some(os) = &self.os {
            if let Some(name) = &os.name {
                if name != env.os {
                    return false;
                }
            }
            if let Some(arch) = &os.arch {
                if arch != env.arch {
                    return false;
                }
            }
            if let Some(version) = &os.version {
                match regex_lite::Regex::new(version) {
                    Ok(re) if re.is_match(&env.os_version) => {}
                    _ => return false,
                }
            }
        }
        if let Some(features) = &self.features {
            for (name, wanted) in features {
                if env.features.get(name).copied().unwrap_or(false) != *wanted {
                    return false;
                }
            }
        }
        true
    }
}

/// Mojang's semantics: no rules means allowed; otherwise the last matching rule decides, and nothing matching
/// means disallowed.
pub fn allowed(rules: &[Rule], env: &Environment) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut result = false;
    for rule in rules {
        if rule.matches(env) {
            result = rule.action == RuleAction::Allow;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(os: &'static str, arch: &'static str) -> Environment {
        Environment { os, os_version: "10.0".into(), arch, features: BTreeMap::new() }
    }

    fn rules(json: &str) -> Vec<Rule> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn os_rules() {
        let only_mac = rules(r#"[{"action":"allow","os":{"name":"osx"}}]"#);
        assert!(allowed(&only_mac, &env("osx", "arm64")));
        assert!(!allowed(&only_mac, &env("windows", "x86_64")));
        let not_mac = rules(r#"[{"action":"allow"},{"action":"disallow","os":{"name":"osx"}}]"#);
        assert!(allowed(&not_mac, &env("linux", "x86_64")));
        assert!(!allowed(&not_mac, &env("osx", "x86_64")));
        assert!(allowed(&[], &env("linux", "x86_64")));
    }

    #[test]
    fn arch_and_version() {
        let x86 = rules(r#"[{"action":"allow","os":{"arch":"x86"}}]"#);
        assert!(!allowed(&x86, &env("windows", "x86_64")));
        assert!(allowed(&x86, &env("windows", "x86")));
        let win10 = rules(r#"[{"action":"allow","os":{"name":"windows","version":"^10\\."}}]"#);
        assert!(allowed(&win10, &env("windows", "x86_64")));
        let mut old = env("windows", "x86_64");
        old.os_version = "6.1".into();
        assert!(!allowed(&win10, &old));
    }

    #[test]
    fn features() {
        let custom = rules(r#"[{"action":"allow","features":{"has_custom_resolution":true}}]"#);
        assert!(!allowed(&custom, &env("linux", "x86_64")));
        assert!(allowed(&custom, &env("linux", "x86_64").with_feature("has_custom_resolution", true)));
        let demo = rules(r#"[{"action":"allow","features":{"is_demo_user":true}}]"#);
        assert!(!allowed(&demo, &env("linux", "x86_64").with_feature("has_custom_resolution", true)));
    }
}
