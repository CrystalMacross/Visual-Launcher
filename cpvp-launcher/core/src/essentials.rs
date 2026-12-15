//! Settings of the built-in CPVP Essentials, edited from the launcher. The mod keeps them in
//! `config/cpvp-essentials.json` of the instance and picks up changes within a second, even while the game runs.

use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::error::{coded, Result};
use crate::{fsutil, instances, Paths};

enum Type {
    Bool,
    Int(i64, i64),
    Color,
}

/// Everything the launcher may change, with its type and range (the same ranges the mod enforces).
const KEYS: &[(&str, Type)] = &[
    ("crystalOptimizer", Type::Bool),
    ("crystalGhostProtection", Type::Bool),
    ("anchorOptimizer", Type::Bool),
    ("noExplosionSounds", Type::Bool),
    ("explosionVolume", Type::Int(0, 100)),
    ("noExplosionParticles", Type::Bool),
    ("hideExplosionDebris", Type::Bool),
    ("lowFire", Type::Bool),
    ("fireLowering", Type::Int(0, 100)),
    ("fireOpacity", Type::Int(10, 100)),
    ("lowShield", Type::Bool),
    ("shieldLowering", Type::Int(0, 100)),
    ("noFire", Type::Bool),
    ("hideEntityFire", Type::Bool),
    ("motionBlur", Type::Bool),
    ("motionBlurStrength", Type::Int(5, 100)),
    ("damageTint", Type::Bool),
    ("hitColor", Type::Color),
    ("hitStrength", Type::Int(0, 100)),
    ("totemTweaks", Type::Bool),
    ("totemAnimation", Type::Bool),
    ("totemAnimationScale", Type::Int(10, 100)),
    ("totemParticles", Type::Bool),
    ("totemParticleAmount", Type::Int(5, 100)),
    ("totemSound", Type::Bool),
    ("popCounter", Type::Bool),
];

pub fn path(paths: &Paths, id: &str) -> PathBuf {
    paths.game_dir(id).join("config").join("cpvp-essentials.json")
}

/// The saved settings (empty when the mod has not run yet: then its defaults apply).
pub fn read(paths: &Paths, id: &str) -> Result<Map<String, Value>> {
    instances::check_id(id)?;
    Ok(match fsutil::read_json::<Value>(&path(paths, id)) {
        Ok(Some(Value::Object(map))) => map,
        Ok(_) => Map::new(),
        Err(e) => {
            log::warn!("CPVP Essentials settings of {id} unreadable: {e}");
            Map::new()
        }
    })
}

/// Merges `changes` into the saved settings; unknown keys and wrong types are refused, numbers are clamped.
pub fn write(paths: &Paths, id: &str, changes: &Map<String, Value>) -> Result<Map<String, Value>> {
    let mut settings = read(paths, id)?;
    for (key, value) in changes {
        let Some((_, kind)) = KEYS.iter().find(|(k, _)| k == key) else {
            return Err(coded("essentials.unknown", format!("unknown setting {key}")));
        };
        let clean = match (kind, value) {
            (Type::Bool, Value::Bool(b)) => Value::Bool(*b),
            (Type::Int(min, max), Value::Number(n)) if n.as_f64().is_some() => {
                Value::from((n.as_f64().unwrap().round() as i64).clamp(*min, *max))
            }
            (Type::Color, Value::Number(n)) if n.as_i64().is_some() => Value::from(n.as_i64().unwrap() & 0xFF_FFFF),
            _ => return Err(coded("essentials.invalid", format!("wrong value for {key}"))),
        };
        settings.insert(key.clone(), clean);
    }
    fsutil::write_atomic(&path(paths, id), &serde_json::to_vec_pretty(&Value::Object(settings.clone()))?)?;
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merge_and_validate() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        assert!(read(&paths, "a-1").unwrap().is_empty());
        std::fs::create_dir_all(path(&paths, "a-1").parent().unwrap()).unwrap();
        std::fs::write(path(&paths, "a-1"), r#"{"lastPage":"totem_tweaks","damageTint":true}"#).unwrap();

        let changes = json!({"damageTint": false, "hitStrength": 140, "hitColor": 0x1239FF6A});
        let saved = write(&paths, "a-1", changes.as_object().unwrap()).unwrap();
        assert_eq!(saved["damageTint"], json!(false));
        assert_eq!(saved["hitStrength"], json!(100));
        assert_eq!(saved["hitColor"], json!(0x39FF6A));
        // what the launcher does not know stays untouched
        assert_eq!(read(&paths, "a-1").unwrap()["lastPage"], json!("totem_tweaks"));

        assert!(write(&paths, "a-1", json!({"evil": 1}).as_object().unwrap()).is_err());
        assert!(write(&paths, "a-1", json!({"noFire": "yes"}).as_object().unwrap()).is_err());
        assert!(read(&paths, "../x").is_err());
    }
}
