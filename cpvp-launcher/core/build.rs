//! Embeds the built-in mods (CPVP Essentials and CPVP Boost, each for Minecraft 1.21.11 and 26.4) into the launcher.
//!
//! Each jar comes from an environment variable (set by CI) or, for local builds, from the newest jar that Gradle
//! left in the mod's `build/libs` (`versions/26.4/build/libs` for 26.4). Without a jar the launcher still builds, just
//! without that built-in mod.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

struct BuiltIn {
    /// File name prefix, e.g. `cpvp-essentials`.
    name: &'static str,
    /// Minecraft version the jar is for.
    game: &'static str,
    /// Where Gradle leaves the jar, relative to the repository root.
    libs: &'static str,
    /// Environment variable with the path of the jar (CI).
    jar_env: &'static str,
    /// Environment variable the version is handed to the crate in.
    version_env: &'static str,
    /// File name in OUT_DIR the jar is copied to.
    out_file: &'static str,
}

const BUILT_IN: [BuiltIn; 4] = [
    BuiltIn {
        name: "cpvp-essentials",
        game: "1.21.11",
        libs: "cpvp-essentials/build/libs",
        jar_env: "CPVP_ESSENTIALS_JAR",
        version_env: "CPVP_ESSENTIALS_VERSION",
        out_file: "cpvp-essentials.jar",
    },
    BuiltIn {
        name: "cpvp-boost",
        game: "1.21.11",
        libs: "cpvp-boost/build/libs",
        jar_env: "CPVP_BOOST_JAR",
        version_env: "CPVP_BOOST_VERSION",
        out_file: "cpvp-boost.jar",
    },
    BuiltIn {
        name: "cpvp-essentials",
        game: "26.4",
        libs: "cpvp-essentials/versions/26.4/build/libs",
        jar_env: "CPVP_ESSENTIALS_JAR_26_4",
        version_env: "CPVP_ESSENTIALS_VERSION_26_4",
        out_file: "cpvp-essentials-26.4.jar",
    },
    BuiltIn {
        name: "cpvp-boost",
        game: "26.4",
        libs: "cpvp-boost/versions/26.4/build/libs",
        jar_env: "CPVP_BOOST_JAR_26_4",
        version_env: "CPVP_BOOST_VERSION_26_4",
        out_file: "cpvp-boost-26.4.jar",
    },
];

/// `cpvp-essentials-1.2.0.jar` -> [1, 2, 0]; for a jar of another Minecraft version the file name carries it:
/// `cpvp-essentials-1.2.0+26.4.jar`.
fn version_of(m: &BuiltIn, path: &Path) -> Option<Vec<u32>> {
    let file = path.file_name()?.to_str()?;
    let rest = file.strip_prefix(m.name)?.strip_prefix('-')?.strip_suffix(".jar")?;
    let version = match rest.split_once('+') {
        Some((version, game)) if game == m.game => version,
        Some(_) => return None,
        None if m.game == "1.21.11" => rest,
        None => return None,
    };
    version.split('.').map(|part| part.parse().ok()).collect()
}

fn embed(out: &Path, repo: &Path, m: &BuiltIn) {
    println!("cargo:rerun-if-env-changed={}", m.jar_env);
    let libs = repo.join(m.libs);
    println!("cargo:rerun-if-changed={}", libs.display());

    let jar = match env::var_os(m.jar_env) {
        Some(path) if path.is_empty() => panic!("{} is set but empty", m.jar_env),
        Some(path) => Some(PathBuf::from(path)),
        None => fs::read_dir(&libs).ok().and_then(|dir| {
            dir.filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| version_of(m, path).is_some())
                .max_by_key(|path| version_of(m, path))
        }),
    };

    let dest = out.join(m.out_file);
    let version = match jar {
        Some(path) => {
            let Some(version) = version_of(m, &path) else {
                panic!("{} must point to a {} jar for Minecraft {}, got {}", m.jar_env, m.name, m.game, path.display());
            };
            fs::copy(&path, &dest).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            println!("cargo:rerun-if-changed={}", path.display());
            version.iter().map(u32::to_string).collect::<Vec<_>>().join(".")
        }
        None => {
            println!(
                "cargo:warning={} jar for Minecraft {} not found: building the launcher without it",
                m.name, m.game
            );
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
        && groups
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(g, len)| g.len() == len && g.chars().all(|c| c.is_ascii_hexdigit()))
}

fn main() {
    println!("cargo:rerun-if-env-changed=CPVP_MSA_CLIENT_ID");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo = manifest_dir.join("../..");
    for m in &BUILT_IN {
        embed(&out, &repo, m);
    }
    // CI passes the repository variable even when it is not set, so empty means "the default".
    let client_id = env::var("CPVP_MSA_CLIENT_ID").map(|id| id.trim().to_owned()).unwrap_or_default();
    let client_id = if client_id.is_empty() { DEFAULT_CLIENT_ID.to_owned() } else { client_id };
    if !is_guid(&client_id) {
        panic!(
            "CPVP_MSA_CLIENT_ID must be an Azure application (client) ID like {DEFAULT_CLIENT_ID}, got {client_id:?}"
        );
    }
    println!("cargo:rustc-env=CPVP_MSA_CLIENT_ID={client_id}");
}
