//! Embeds the built-in mods (CPVP Essentials and CPVP Boost) into the launcher.
//!
//! Each jar comes from an environment variable (set by CI) or, for local builds, from the newest
//! `<name>-<version>.jar` that Gradle left in the mod's `build/libs`. Without a jar the launcher still builds, just
//! without that built-in mod.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

struct BuiltIn {
    /// File name prefix and Gradle project folder, e.g. `cpvp-essentials`.
    name: &'static str,
    /// Environment variable with the path of the jar (CI).
    jar_env: &'static str,
    /// Environment variable the version is handed to the crate in.
    version_env: &'static str,
}

const BUILT_IN: [BuiltIn; 2] = [
    BuiltIn { name: "cpvp-essentials", jar_env: "CPVP_ESSENTIALS_JAR", version_env: "CPVP_ESSENTIALS_VERSION" },
    BuiltIn { name: "cpvp-boost", jar_env: "CPVP_BOOST_JAR", version_env: "CPVP_BOOST_VERSION" },
];

fn version_of(name: &str, path: &Path) -> Option<Vec<u32>> {
    let file = path.file_name()?.to_str()?;
    let version = file.strip_prefix(name)?.strip_prefix('-')?.strip_suffix(".jar")?;
    version.split('.').map(|part| part.parse().ok()).collect()
}

fn embed(out: &Path, manifest_dir: &Path, m: &BuiltIn) {
    println!("cargo:rerun-if-env-changed={}", m.jar_env);
    let libs = manifest_dir.join("../..").join(m.name).join("build/libs");
    println!("cargo:rerun-if-changed={}", libs.display());

    let jar = match env::var_os(m.jar_env) {
        Some(path) if path.is_empty() => panic!("{} is set but empty", m.jar_env),
        Some(path) => Some(PathBuf::from(path)),
        None => fs::read_dir(&libs).ok().and_then(|dir| {
            dir.filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| version_of(m.name, path).is_some())
                .max_by_key(|path| version_of(m.name, path))
        }),
    };

    let dest = out.join(format!("{}.jar", m.name));
    let version = match jar {
        Some(path) => {
            let Some(version) = version_of(m.name, &path) else {
                panic!("{} must point to a file named {}-<version>.jar, got {}", m.jar_env, m.name, path.display());
            };
            fs::copy(&path, &dest).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            println!("cargo:rerun-if-changed={}", path.display());
            version.iter().map(u32::to_string).collect::<Vec<_>>().join(".")
        }
        None => {
            println!("cargo:warning={} jar not found: building the launcher without it", m.name);
            fs::write(&dest, b"").unwrap();
            String::new()
        }
    };
    println!("cargo:rustc-env={}={version}", m.version_env);
}

/// The CPVP Launcher's own Azure app (Entra ID, personal Microsoft accounts only, public client with the
/// redirect URI `http://localhost`). A client ID is not a secret. Forks set `CPVP_MSA_CLIENT_ID` to their own app.
const DEFAULT_CLIENT_ID: &str = "2f228208-2bba-4b99-8409-e2cbeeb3ef1c";

/// `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` with hex digits.
fn is_guid(id: &str) -> bool {
    let groups: Vec<&str> = id.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(g, len)| g.len() == len && g.chars().all(|c| c.is_ascii_hexdigit()))
}

fn main() {
    println!("cargo:rerun-if-env-changed=CPVP_MSA_CLIENT_ID");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    for m in &BUILT_IN {
        embed(&out, &manifest_dir, m);
    }
    // CI passes the repository variable even when it is not set, so empty means "the default".
    let client_id = env::var("CPVP_MSA_CLIENT_ID").map(|id| id.trim().to_owned()).unwrap_or_default();
    let client_id = if client_id.is_empty() { DEFAULT_CLIENT_ID.to_owned() } else { client_id };
    if !is_guid(&client_id) {
        panic!("CPVP_MSA_CLIENT_ID must be an Azure application (client) ID like {DEFAULT_CLIENT_ID}, got {client_id:?}");
    }
    println!("cargo:rustc-env=CPVP_MSA_CLIENT_ID={client_id}");
}
