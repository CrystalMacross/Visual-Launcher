//! FPS boost: the built-in CPVP Boost mod and its settings, graphics options for high frame rates, and (on Windows)
//! the fast graphics card and a higher process priority for the game.

use serde_json::{Map, Value};

use crate::error::{coded, Result};
use crate::{fsutil, instances, Paths};

/// The switches of CPVP Boost the launcher may change. All are on by default; the mod reads
/// `config/cpvp-boost.json` again within a second, also while the game is running.
pub const BOOST_KEYS: &[&str] = &["entityCulling", "particleCulling", "fastChunkRendering"];

fn boost_path(paths: &Paths, id: &str) -> std::path::PathBuf {
    paths.game_dir(id).join("config").join("cpvp-boost.json")
}

/// The file as it is (empty if missing or unreadable).
fn read_boost_file(paths: &Paths, id: &str) -> Result<Map<String, Value>> {
    instances::check_id(id)?;
    Ok(match fsutil::read_json::<Value>(&boost_path(paths, id)) {
        Ok(Some(Value::Object(map))) => map,
        Ok(_) => Map::new(),
        Err(e) => {
            log::warn!("CPVP Boost settings of {id} unreadable: {e}");
            Map::new()
        }
    })
}

/// CPVP Boost's settings of an instance; switches that were never saved are on.
pub fn boost_settings(paths: &Paths, id: &str) -> Result<Map<String, Value>> {
    let saved = read_boost_file(paths, id)?;
    Ok(BOOST_KEYS
        .iter()
        .map(|key| (key.to_string(), Value::Bool(saved.get(*key).and_then(Value::as_bool).unwrap_or(true))))
        .collect())
}

/// Merges `changes` into CPVP Boost's settings; unknown keys and values that are not true/false are refused.
/// Whatever else the mod keeps in its file stays as it is.
pub fn save_boost_settings(paths: &Paths, id: &str, changes: &Map<String, Value>) -> Result<Map<String, Value>> {
    let mut file = read_boost_file(paths, id)?;
    for (key, value) in boost_settings(paths, id)? {
        file.insert(key, value);
    }
    for (key, value) in changes {
        if !BOOST_KEYS.contains(&key.as_str()) {
            return Err(coded("boost.unknown", format!("unknown setting {key}")));
        }
        let Value::Bool(on) = value else {
            return Err(coded("boost.invalid", format!("wrong value for {key}")));
        };
        file.insert(key.clone(), Value::Bool(*on));
    }
    fsutil::write_atomic(&boost_path(paths, id), &serde_json::to_vec_pretty(&Value::Object(file))?)?;
    boost_settings(paths, id)
}

/// Graphics options for high frame rates: no VSync and no frame cap, fast leaves and clouds off, fewer particles,
/// no entity shadows, no smooth lighting or biome blending, no chunk fade-in. Render and simulation distance are
/// only lowered (to 12 and 8), never raised. Everything else in `options.txt` stays as it is.
pub const OPTIONS: &[(&str, &str)] = &[
    ("enableVsync", "false"),
    ("maxFps", "260"),
    ("graphicsPreset", "\"custom\""),
    ("renderClouds", "\"false\""),
    ("particles", "1"),
    ("entityShadows", "false"),
    ("ao", "false"),
    ("biomeBlendRadius", "0"),
    ("cutoutLeaves", "false"),
    ("improvedTransparency", "false"),
    ("entityDistanceScaling", "0.75"),
    ("prioritizeChunkUpdates", "0"),
    ("chunkSectionFadeInTime", "0.0"),
    ("weatherRadius", "5"),
];

/// Applies [`OPTIONS`] to the instance's `options.txt` (the game must not be running: it writes the file when it
/// closes). Returns how many values changed.
pub fn apply_options(paths: &Paths, id: &str) -> Result<usize> {
    instances::check_id(id)?;
    let path = paths.game_dir(id).join("options.txt");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut changed = 0;
    let mut set = |key: &str, value: String, lines: &mut Vec<String>| {
        let prefix = format!("{key}:");
        match lines.iter_mut().find(|l| l.starts_with(&prefix)) {
            Some(line) if line[prefix.len()..] == value => {}
            Some(line) => {
                *line = format!("{prefix}{value}");
                changed += 1;
            }
            None => {
                lines.push(format!("{prefix}{value}"));
                changed += 1;
            }
        }
    };
    for (key, value) in OPTIONS {
        set(key, (*value).to_owned(), &mut lines);
    }
    for (key, max) in [("renderDistance", 12), ("simulationDistance", 8)] {
        let current =
            lines.iter().find_map(|l| l.strip_prefix(&format!("{key}:"))).and_then(|v| v.trim().parse::<u32>().ok());
        if current.is_none_or(|c| c > max) {
            set(key, max.to_string(), &mut lines);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    crate::fsutil::write_atomic(&path, out.as_bytes())?;
    Ok(changed)
}

/// Windows: run this Java on the high-performance graphics card. Laptops with two GPUs otherwise often run
/// Minecraft on the weak integrated one. This is the per-app setting of Windows' graphics settings page
/// (HKCU\Software\Microsoft\DirectX\UserGpuPreferences); it has no effect on PCs with one GPU.
#[cfg(windows)]
pub fn prefer_high_performance_gpu(java: &std::path::Path) -> Result<()> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE,
        REG_SZ,
    };
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let subkey = wide("Software\\Microsoft\\DirectX\\UserGpuPreferences");
    let data = wide("GpuPreference=2;");
    let mut targets = vec![java.to_path_buf()];
    if let Some(dir) = java.parent() {
        targets.push(dir.join("java.exe"));
    }
    // SAFETY: plain Win32 registry calls with valid, NUL-terminated buffers; the key is closed again.
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        );
        if status != 0 {
            return Err(coded("fps.gpu", format!("registry error {status}")));
        }
        for target in targets {
            let name = wide(&target.display().to_string());
            RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, data.as_ptr() as *const u8, (data.len() * 2) as u32);
        }
        RegCloseKey(key);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn prefer_high_performance_gpu(_java: &std::path::Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_settings_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::create_dir_all(paths.game_dir("pvp-1")).unwrap();
        let defaults = boost_settings(&paths, "pvp-1").unwrap();
        assert!(BOOST_KEYS.iter().all(|k| defaults[*k] == Value::Bool(true)), "everything on before the first start");

        let mut change = Map::new();
        change.insert("particleCulling".into(), Value::Bool(false));
        let saved = save_boost_settings(&paths, "pvp-1", &change).unwrap();
        assert_eq!(saved["particleCulling"], Value::Bool(false));
        assert_eq!(saved["entityCulling"], Value::Bool(true));
        let text = std::fs::read_to_string(paths.game_dir("pvp-1").join("config/cpvp-boost.json")).unwrap();
        assert!(text.contains("\"particleCulling\": false") && text.contains("\"fastChunkRendering\": true"));
        assert_eq!(boost_settings(&paths, "pvp-1").unwrap()["particleCulling"], Value::Bool(false));

        // keys the launcher does not know (from a newer mod) survive a save
        let path = paths.game_dir("pvp-1").join("config/cpvp-boost.json");
        let mut json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        json["futureSwitch"] = Value::from(3);
        std::fs::write(&path, json.to_string()).unwrap();
        save_boost_settings(&paths, "pvp-1", &change).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"futureSwitch\": 3"));

        let mut bad = Map::new();
        bad.insert("renderDistance".into(), Value::Bool(true));
        assert!(save_boost_settings(&paths, "pvp-1", &bad).is_err());
        let mut bad = Map::new();
        bad.insert("entityCulling".into(), Value::from(1));
        assert!(save_boost_settings(&paths, "pvp-1", &bad).is_err());
        assert!(boost_settings(&paths, "../x").is_err());
    }

    #[test]
    fn options_preset() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let game = paths.game_dir("pvp-1");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(
            game.join("options.txt"),
            "version:4556\nenableVsync:true\nmaxFps:120\nrenderDistance:24\nsimulationDistance:6\nfov:0.5\nkey_key.attack:key.mouse.left\n",
        )
        .unwrap();
        let changed = apply_options(&paths, "pvp-1").unwrap();
        let text = std::fs::read_to_string(game.join("options.txt")).unwrap();
        assert!(text.contains("enableVsync:false\n"));
        assert!(text.contains("maxFps:260\n"));
        assert!(text.contains("renderClouds:\"false\"\n"));
        assert!(text.contains("renderDistance:12\n"), "lowered");
        assert!(text.contains("simulationDistance:6\n"), "never raised");
        assert!(text.contains("fov:0.5\n") && text.contains("key_key.attack:key.mouse.left\n"), "rest untouched");
        assert!(text.starts_with("version:4556\n"));
        assert!(changed >= OPTIONS.len());
        // applying twice changes nothing
        assert_eq!(apply_options(&paths, "pvp-1").unwrap(), 0);
        // no options.txt yet: one is created with the preset
        std::fs::create_dir_all(paths.game_dir("new-1")).unwrap();
        apply_options(&paths, "new-1").unwrap();
        assert!(std::fs::read_to_string(paths.game_dir("new-1").join("options.txt")).unwrap().contains("maxFps:260"));
        assert!(apply_options(&paths, "../x").is_err());
    }
}
