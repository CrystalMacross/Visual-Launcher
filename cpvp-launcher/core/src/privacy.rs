//! Data protection (GDPR): what is stored, a copy of it (Art. 15 and 20), erasure (Art. 17) and storage
//! limitation (Art. 5 (1) e) for log files.

use std::io::Write;
use std::path::Path;

use serde::Serialize;

use crate::accounts::Accounts;
use crate::error::Result;
use crate::{content, fsutil, instances, logger, now_secs, Paths};

/// Deletes launcher logs older than `days` and leftovers of earlier runs. Returns how many files were deleted.
pub fn cleanup(paths: &Paths, days: u32) -> usize {
    let mut removed = 0;
    let max_age = std::time::Duration::from_secs(u64::from(days) * 86_400);
    if let Ok(entries) = std::fs::read_dir(paths.logs()) {
        for entry in entries.flatten() {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > max_age);
            if old && std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
    }
    // Argument files (they may hold a token) and download parts from a crash or a killed launcher.
    let _ = fsutil::remove_all(&paths.tmp());
    removed
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub data_dir: String,
    pub accounts: usize,
    pub keychain_persistent: bool,
    pub instances: usize,
    pub logs_bytes: u64,
    pub cache_bytes: u64,
    pub game_files_bytes: u64,
    pub instances_bytes: u64,
}

pub fn overview(paths: &Paths, accounts: &Accounts) -> Overview {
    Overview {
        data_dir: paths.root().display().to_string(),
        accounts: accounts.list().len(),
        keychain_persistent: accounts.store().persistent(),
        instances: instances::list(paths).len(),
        logs_bytes: fsutil::dir_size(&paths.logs()),
        cache_bytes: fsutil::dir_size(&paths.cache()),
        game_files_bytes: [paths.libraries(), paths.assets(), paths.versions(), paths.runtimes(), paths.meta()]
            .iter()
            .map(|p| fsutil::dir_size(p))
            .sum(),
        instances_bytes: fsutil::dir_size(&paths.instances()),
    }
}

const README: &str = "CPVP Launcher – Datenauskunft / data export\n\
=========================================\n\n\
DE: Diese Datei enthält alle personenbezogenen Daten, die der CPVP Launcher auf diesem Computer\n\
gespeichert hat (Art. 15 und 20 DSGVO). Der Launcher selbst sendet keine Nutzungs- oder Analysedaten.\n\n\
  accounts.json        Angemeldete Konten: Minecraft-Name, UUID, Skin-Link, Zeitpunkte\n\
  keychain.txt         Welche Anmeldedaten im Schlüsselbund des Systems liegen (ohne die Werte)\n\
  settings.json        Deine Einstellungen\n\
  instances/*.json     Deine Instanzen: Name, Version, Spielzeit, zuletzt gespielt\n\
  instances/*-content.json  Herkunft der Mods und Pakete (Modrinth oder eigener Upload)\n\
  logs/                Protokolle des Launchers (Zugangsdaten sind darin unkenntlich gemacht)\n\n\
Spielstände, Screenshots und die Protokolle von Minecraft selbst liegen in den Instanz-Ordnern.\n\n\
EN: This archive contains all personal data the CPVP Launcher stored on this computer (GDPR Art. 15\n\
and 20). Tokens are kept in the system keychain; keychain.txt lists them without their values.\n";

/// Writes a ZIP with everything the launcher stored about the user.
pub fn export(paths: &Paths, accounts: &Accounts, dest: &Path) -> Result<()> {
    let tmp = dest.with_extension(format!("{}.part", fsutil::random_suffix()));
    let result = (|| -> Result<()> {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&tmp)?);
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut add = |name: &str, data: &[u8]| -> Result<()> {
            zip.start_file(name, options)?;
            zip.write_all(data)?;
            Ok(())
        };
        add("LIESMICH.txt", README.as_bytes())?;
        let list = accounts.list();
        add("accounts.json", &serde_json::to_vec_pretty(&list)?)?;
        let mut keychain = format!("Exportiert am / exported on {}\n\n", logger::date_string(now_secs()));
        keychain.push_str(if accounts.store().persistent() {
            "Speicherort: Schlüsselbund des Betriebssystems (Dienst \"CPVP Launcher\")\n"
        } else {
            "Speicherort: nur im Arbeitsspeicher (kein Schlüsselbund verfügbar)\n"
        });
        for account in &list {
            let state =
                if accounts.has_tokens(&account.uuid) { "vorhanden / present" } else { "nicht vorhanden / none" };
            keychain.push_str(&format!(
                "- {}: Microsoft-Aktualisierungstoken und Minecraft-Sitzungstoken ({state})\n",
                account.name
            ));
        }
        add("keychain.txt", keychain.as_bytes())?;
        if let Ok(settings) = std::fs::read(paths.settings_file()) {
            add("settings.json", &settings)?;
        }
        for instance in instances::list(paths) {
            add(&format!("instances/{}.json", instance.id), &serde_json::to_vec_pretty(&instance)?)?;
            let index = content::load_index(paths, &instance.id);
            if !index.is_empty() {
                add(&format!("instances/{}-content.json", instance.id), &serde_json::to_vec_pretty(&index)?)?;
            }
        }
        if let Ok(entries) = std::fs::read_dir(paths.logs()) {
            for entry in entries.flatten() {
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    add(&format!("logs/{name}"), crate::redact::redact_patterns(&text).as_bytes())?;
                }
            }
        }
        zip.finish()?;
        Ok(())
    })();
    match result {
        Ok(()) => {
            std::fs::rename(&tmp, dest)?;
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EraseScope {
    /// Accounts and tokens, settings, logs, caches, and the game's own logs and crash reports.
    Personal,
    /// Everything, including instances (worlds!) and downloaded game files.
    Everything,
}

/// Erasure. With `Personal` instances stay, but their logs (which contain the player name and chat) go.
pub fn erase(paths: &Paths, accounts: &Accounts, scope: EraseScope) -> Result<()> {
    accounts.remove_all()?;
    match scope {
        EraseScope::Personal => {
            for path in [paths.settings_file(), paths.accounts_file(), paths.logs(), paths.cache(), paths.tmp()] {
                fsutil::remove_all(&path)?;
            }
            for instance in instances::list(paths) {
                let game = paths.game_dir(&instance.id);
                for sub in ["logs", "crash-reports", "command_history.txt"] {
                    fsutil::remove_all(&game.join(sub))?;
                }
            }
        }
        EraseScope::Everything => {
            if let Ok(entries) = std::fs::read_dir(paths.root()) {
                for entry in entries.flatten() {
                    // The open log file cannot be deleted on Windows; it is emptied with the rest of `logs` next start.
                    let _ = fsutil::remove_all(&entry.path());
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{Profile, Session};
    use crate::keychain::MemoryStore;
    use std::io::Read;
    use std::sync::Arc;
    use zeroize::Zeroizing;

    fn setup() -> (tempfile::TempDir, Paths, Accounts) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let accounts = Accounts::load(paths.clone(), Arc::new(MemoryStore::default()));
        accounts
            .add(&Session {
                refresh_token: Zeroizing::new("refresh-secret-abcdefgh".into()),
                mc_token: Zeroizing::new("mc-secret-abcdefghijkl".into()),
                mc_expires_at: now_secs() + 3600,
                profile: Profile {
                    id: "00112233445566778899aabbccddeeff".into(),
                    name: "Steve".into(),
                    skin_url: None,
                },
            })
            .unwrap();
        let inst = instances::create(
            &paths,
            instances::NewInstance {
                name: "PvP".into(),
                game_version: "1.21.11".into(),
                loader: instances::Loader::Fabric,
                loader_version: None,
                icon: None,
            },
        )
        .unwrap();
        std::fs::create_dir_all(paths.game_dir(&inst.id).join("logs")).unwrap();
        std::fs::write(paths.game_dir(&inst.id).join("logs/latest.log"), "Steve: hi").unwrap();
        std::fs::create_dir_all(paths.game_dir(&inst.id).join("saves/World")).unwrap();
        std::fs::create_dir_all(paths.logs()).unwrap();
        std::fs::write(paths.logs().join("launcher-2026-01-01.log"), "--accessToken abcdefghijklmnopqrstuvwxyz")
            .unwrap();
        crate::settings::Settings::default().save(&paths).unwrap();
        (dir, paths, accounts)
    }

    #[test]
    fn export_has_everything_but_secrets() {
        let (dir, paths, accounts) = setup();
        let dest = dir.path().join("export.zip");
        export(&paths, &accounts, &dest).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&dest).unwrap()).unwrap();
        let mut all = String::new();
        let mut names = Vec::new();
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).unwrap();
            names.push(f.name().unwrap().to_string());
            f.read_to_string(&mut all).unwrap();
        }
        for expected in ["LIESMICH.txt", "accounts.json", "keychain.txt", "settings.json"] {
            assert!(names.iter().any(|n| n == expected), "{names:?}");
        }
        assert!(names.iter().any(|n| n.starts_with("instances/pvp-")));
        assert!(names.iter().any(|n| n.starts_with("logs/")));
        assert!(all.contains("Steve"));
        assert!(!all.contains("secret-abcdefgh"));
        assert!(!all.contains("abcdefghijklmnopqrstuvwxyz"));
    }

    #[test]
    fn erase_personal_keeps_worlds() {
        let (_dir, paths, accounts) = setup();
        let id = instances::list(&paths)[0].id.clone();
        erase(&paths, &accounts, EraseScope::Personal).unwrap();
        assert!(accounts.list().is_empty());
        assert!(!paths.accounts_file().exists());
        assert!(!paths.settings_file().exists());
        assert!(!paths.logs().exists());
        assert!(!paths.game_dir(&id).join("logs").exists());
        assert!(paths.game_dir(&id).join("saves/World").exists());
    }

    #[test]
    fn erase_everything() {
        let (_dir, paths, accounts) = setup();
        erase(&paths, &accounts, EraseScope::Everything).unwrap();
        assert_eq!(std::fs::read_dir(paths.root()).unwrap().count(), 0);
    }

    #[test]
    fn retention() {
        let (_dir, paths, _accounts) = setup();
        std::fs::create_dir_all(paths.tmp()).unwrap();
        std::fs::write(paths.tmp().join("launch-x.args"), "token").unwrap();
        // the log file is new: kept
        assert_eq!(cleanup(&paths, 14), 0);
        assert!(!paths.tmp().exists());
        let old = std::fs::File::options().write(true).open(paths.logs().join("launcher-2026-01-01.log")).unwrap();
        old.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(20 * 86_400)).unwrap();
        assert_eq!(cleanup(&paths, 14), 1);
    }
}
