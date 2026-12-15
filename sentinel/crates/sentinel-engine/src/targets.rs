//! Scan-Ziele: typische Malware-Fundorte, laufende Prozesse, Autostart, Laufwerke.

use std::path::{Path, PathBuf};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Entfernt Pfade, die schon in einem anderen enthalten sind, sowie nicht vorhandene.
fn tidy(mut v: Vec<PathBuf>) -> Vec<PathBuf> {
    v.retain(|p| p.exists());
    v.sort();
    v.dedup();
    let snapshot = v.clone();
    v.retain(|p| !snapshot.iter().any(|other| other != p && p.starts_with(other)));
    v
}

pub fn startup_folders() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(windows)]
    {
        if let Some(appdata) = dirs::data_dir() {
            v.push(appdata.join(r"Microsoft\Windows\Start Menu\Programs\Startup"));
        }
        if let Some(pd) = std::env::var_os("ProgramData") {
            v.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs\StartUp"));
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(cfg) = dirs::config_dir() {
            v.push(cfg.join("autostart"));
        }
        v.push(PathBuf::from("/etc/xdg/autostart"));
    }
    v
}

/// Schnellscan: Downloads, Desktop, Temp, Autostart und – unter Windows – AppData/ProgramData.
pub fn quick_scan_roots() -> Vec<PathBuf> {
    let mut v = Vec::new();
    v.extend(dirs::download_dir());
    v.extend(dirs::desktop_dir());
    v.push(std::env::temp_dir());
    v.extend(startup_folders());
    #[cfg(windows)]
    {
        v.extend(dirs::data_dir()); // %APPDATA%
        if let Some(pd) = std::env::var_os("ProgramData") {
            v.push(PathBuf::from(pd));
        }
        v.push(PathBuf::from(r"C:\Users\Public"));
        v.push(PathBuf::from(r"C:\Windows\Temp"));
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = dirs::home_dir() {
            v.push(home.join(".local/bin"));
        }
        v.push(PathBuf::from("/tmp"));
        v.push(PathBuf::from("/var/tmp"));
    }
    tidy(v)
}

/// Vollständiger Scan: alle festen Laufwerke (Windows) bzw. das Wurzelverzeichnis (sonst).
pub fn full_scan_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        if let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() {
            let roots: Vec<PathBuf> = disks.iter().filter(|d| !d.is_removable()).map(|d| d.mount_point().to_path_buf()).collect();
            if !roots.is_empty() {
                return tidy(roots);
            }
        }
        return vec![PathBuf::from(r"C:\")];
    }
    #[cfg(not(windows))]
    {
        vec![PathBuf::from("/")]
    }
}

/// Ordner, die der Echtzeitschutz standardmäßig überwacht.
pub fn default_watch_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    v.extend(dirs::download_dir());
    v.extend(dirs::desktop_dir());
    v.push(std::env::temp_dir());
    v.extend(startup_folders());
    tidy(v)
}

/// Programmdateien aller laufenden Prozesse.
pub fn running_process_images() -> Vec<PathBuf> {
    let Ok(mut sys) = System::new() else { return Vec::new() };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet));
    let mut v: Vec<PathBuf> = sys.processes().values().filter_map(|p| p.exe().map(Path::to_path_buf)).collect();
    v.sort();
    v.dedup();
    v.retain(|p| p.is_file());
    v
}

/// Ersetzt `%NAME%` durch Umgebungsvariablen (Windows-Schreibweise).
pub fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name).or_else(|_| std::env::var(name.to_ascii_uppercase())) {
                    Ok(v) if !name.is_empty() => out.push_str(&v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Extrahiert den Programmpfad aus einer Befehlszeile:
/// `"C:\Programme\x\a.exe" /silent`, `C:\Programme\x\a.exe /silent`, `a.exe -x`.
pub fn parse_command_line_exe(cmd: &str) -> Option<PathBuf> {
    let cmd = cmd.trim();
    if cmd.is_empty() {
        return None;
    }
    let first = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        let lower = cmd.to_ascii_lowercase();
        let cut = [".exe", ".com", ".bat", ".cmd", ".scr", ".dll", ".lnk"].iter().filter_map(|ext| lower.find(ext).map(|i| i + ext.len())).min();
        match cut {
            Some(end) => cmd[..end].to_string(),
            None => cmd.split_whitespace().next()?.to_string(),
        }
    };
    let expanded = expand_env(first.trim());
    (!expanded.is_empty()).then(|| PathBuf::from(expanded))
}

/// Programme, die beim Anmelden starten (Registry-Run-Schlüssel unter Windows,
/// `.desktop`-Dateien sonst).
pub fn autostart_executables() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();

    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::*;
        let keys = [
            (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run"),
            (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\RunOnce"),
            (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Run"),
            (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\RunOnce"),
            (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"),
        ];
        for (hive, path) in keys {
            if let Ok(key) = RegKey::predef(hive).open_subkey(path) {
                for (_, value) in key.enum_values().flatten() {
                    // REG_SZ / REG_EXPAND_SZ (UTF-16) als Text lesen
                    if let Ok(cmd) = <String as winreg::types::FromRegValue>::from_reg_value(&value)
                        && let Some(p) = parse_command_line_exe(cmd.trim_end_matches('\0'))
                    {
                        v.push(p);
                    }
                }
            }
        }
    }

    #[cfg(not(windows))]
    {
        for dir in startup_folders() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                v.push(path.clone());
                if path.extension().is_some_and(|x| x == "desktop")
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    for line in text.lines() {
                        if let Some(cmd) = line.strip_prefix("Exec=")
                            && let Some(p) = parse_command_line_exe(cmd)
                        {
                            v.push(resolve_in_path(&p));
                        }
                    }
                }
            }
        }
    }

    v.retain(|p| p.is_file());
    v.sort();
    v.dedup();
    v
}

#[cfg(not(windows))]
fn resolve_in_path(p: &Path) -> PathBuf {
    if p.is_absolute() || p.components().count() > 1 {
        return p.to_path_buf();
    }
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|d| d.join(p))
        .find(|c| c.is_file())
        .unwrap_or_else(|| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lines() {
        assert_eq!(parse_command_line_exe(r#""C:\Program Files\App\a.exe" /silent"#), Some(PathBuf::from(r"C:\Program Files\App\a.exe")));
        assert_eq!(parse_command_line_exe(r"C:\Program Files\App\a.exe /silent -x"), Some(PathBuf::from(r"C:\Program Files\App\a.exe")));
        assert_eq!(parse_command_line_exe("tool --flag"), Some(PathBuf::from("tool")));
        assert_eq!(parse_command_line_exe("   "), None);
    }

    #[test]
    fn env_expansion() {
        // SAFETY-frei: nur lesen; HOME/PATH existieren in jeder Testumgebung, sonst bleibt der Text stehen
        let s = expand_env("%DEFINITIV_NICHT_GESETZT_XYZ%\\a.exe");
        assert_eq!(s, "%DEFINITIV_NICHT_GESETZT_XYZ%\\a.exe");
        assert_eq!(expand_env("50% Rabatt"), "50% Rabatt");
        if let Ok(path) = std::env::var("PATH") {
            assert_eq!(expand_env("%PATH%"), path);
        }
    }

    #[test]
    fn tidy_removes_nested_and_missing() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("a");
        std::fs::create_dir(&sub).unwrap();
        let out = tidy(vec![dir.path().to_path_buf(), sub, dir.path().join("fehlt")]);
        assert_eq!(out, vec![dir.path().to_path_buf()]);
    }

    #[test]
    fn processes_include_ourselves() {
        let me = std::env::current_exe().unwrap();
        let imgs = running_process_images();
        // Unter Windows liefert sysinfo Pfade ggf. in anderer Schreibweise (Groß-/Kleinschreibung, Präfix) – der
        // Dateiname des Testprogramms ist eindeutig und genügt.
        let name = me.file_name().map(|n| n.to_ascii_lowercase());
        assert!(imgs.iter().any(|p| p.file_name().map(|n| n.to_ascii_lowercase()) == name), "eigenes Abbild fehlt in {} Einträgen", imgs.len());
    }
}
