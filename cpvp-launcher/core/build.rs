//! Embeds the CPVP Essentials mod into the launcher.
//!
//! The jar comes from `CPVP_ESSENTIALS_JAR` (set by CI) or, for local builds, from the newest
//! `cpvp-essentials-<version>.jar` that Gradle left in `../../cpvp-essentials/build/libs`. Without a jar the
//! launcher still builds, just without the built-in mod.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn version_of(path: &Path) -> Option<Vec<u32>> {
    let name = path.file_name()?.to_str()?;
    let version = name.strip_prefix("cpvp-essentials-")?.strip_suffix(".jar")?;
    version.split('.').map(|part| part.parse().ok()).collect()
}

fn main() {
    println!("cargo:rerun-if-env-changed=CPVP_ESSENTIALS_JAR");
    println!("cargo:rerun-if-env-changed=CPVP_MSA_CLIENT_ID");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let libs = manifest_dir.join("../../cpvp-essentials/build/libs");
    println!("cargo:rerun-if-changed={}", libs.display());

    let jar = match env::var_os("CPVP_ESSENTIALS_JAR") {
        Some(path) if path.is_empty() => panic!("CPVP_ESSENTIALS_JAR is set but empty"),
        Some(path) => Some(PathBuf::from(path)),
        None => fs::read_dir(&libs).ok().and_then(|dir| {
            dir.filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| version_of(path).is_some())
                .max_by_key(|path| version_of(path))
        }),
    };

    let dest = out.join("cpvp-essentials.jar");
    let version = match jar {
        Some(path) => {
            let Some(version) = version_of(&path) else {
                panic!(
                    "CPVP_ESSENTIALS_JAR must point to a file named cpvp-essentials-<version>.jar, got {}",
                    path.display()
                );
            };
            fs::copy(&path, &dest).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            println!("cargo:rerun-if-changed={}", path.display());
            version.iter().map(u32::to_string).collect::<Vec<_>>().join(".")
        }
        None => {
            println!("cargo:warning=CPVP Essentials jar not found: building the launcher without the built-in mod");
            fs::write(&dest, b"").unwrap();
            String::new()
        }
    };
    println!("cargo:rustc-env=CPVP_ESSENTIALS_VERSION={version}");
    println!("cargo:rustc-env=CPVP_MSA_CLIENT_ID={}", env::var("CPVP_MSA_CLIENT_ID").unwrap_or_default().trim());
}
