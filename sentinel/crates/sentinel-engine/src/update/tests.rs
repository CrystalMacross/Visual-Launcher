//! Ende-zu-Ende-Tests: Paket bauen → signieren → aus Ordner/HTTP installieren → Datenbank laden.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ed25519_dalek::SigningKey;

use super::crypto::{self, TrustStore};
use super::error::UpdateError;
use super::manifest::{MANIFEST_FILE, SIGNATURE_FILE, format_version};
use super::pack::{PackOptions, build_pack, verify_pack};
use super::source::testserver::{Reply, TestServer};
use super::source::{DirSource, HttpSource, Source};
use super::updater::{UpdateEvent, UpdateOptions, UpdateOutcome, gunzip_into, rollback, run_update, status};
use crate::filetype::FileKind;
use crate::hashing;
use crate::paths::DataPaths;
use crate::signatures::SignatureDb;

const RULES: &str =
    r#"{"name":"Test-Regeln","rules":[{"name":"Test.Feed.Rule","category":"test","strings":[{"kind":"ascii","pattern":"FEED-TEST-MARKER-123"}]}]}"#;

struct Env {
    dir: tempfile::TempDir,
    paths: DataPaths,
    key: SigningKey,
}

impl Env {
    fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let key = crypto::generate_signing_key().unwrap();
        crypto::add_user_key(&paths, &crypto::encode_public(&key.verifying_key()), "Test-Herausgeber").unwrap();
        Env { dir, paths, key }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Baut ein Paket in `<tmp>/<out>` aus den angegebenen Dateien (Eingabe wird jedes Mal neu angelegt).
    fn publish(&self, out: &str, files: &[(&str, &str)], version: u64) -> PathBuf {
        self.publish_with(out, files, PackOptions { version: Some(version), ..PackOptions::default() })
    }

    fn publish_with(&self, out: &str, files: &[(&str, &str)], opts: PackOptions) -> PathBuf {
        let input = self.path(&format!("in-{out}"));
        let _ = std::fs::remove_dir_all(&input);
        std::fs::create_dir_all(&input).unwrap();
        for (name, content) in files {
            std::fs::write(input.join(name), content).unwrap();
        }
        let out_dir = self.path(out);
        build_pack(&input, &out_dir, &self.key, &opts).unwrap();
        out_dir
    }

    fn run(&self, src: &dyn Source, opts: UpdateOptions) -> (Result<UpdateOutcome, UpdateError>, Vec<UpdateEvent>) {
        let trust = TrustStore::load(&self.paths);
        let mut events = Vec::new();
        let result = run_update(&self.paths, &trust, src, opts, &AtomicBool::new(false), &mut |e| events.push(e));
        (result, events)
    }

    fn installed_version(&self) -> Option<u64> {
        status(&self.paths).installed.map(|i| i.version)
    }
}

fn hash_list(n: usize, seed: &str) -> String {
    let mut s = format!("# name: Test-Liste {seed}\n# category: trojan\n");
    for i in 0..n {
        s.push_str(&hashing::to_hex(&hashing::sha256(format!("{seed}-{i}").as_bytes())));
        s.push('\n');
    }
    s
}

fn serve_dir(dir: PathBuf) -> TestServer {
    TestServer::start(move |req| {
        let rel = req.path.trim_start_matches('/');
        match std::fs::read(dir.join(rel)) {
            Ok(bytes) => Reply::ok(bytes),
            Err(_) => Reply::status(404),
        }
    })
}

#[test]
fn install_from_folder_and_load_into_the_database() {
    let env = Env::new();
    let out = env.publish("pub", &[("rules.json", RULES), ("hashes-1.hashes", &hash_list(50, "a"))], 2026121501);
    assert_eq!(verify_pack(&out, &TrustStore::load(&env.paths)).unwrap().manifest.files.len(), 2);

    let (result, events) = env.run(&DirSource::new(&out), UpdateOptions::default());
    match result.unwrap() {
        UpdateOutcome::Installed { from: None, to: 2026121501, files_downloaded: 2, rules: 1, hashes: 50, .. } => {}
        other => panic!("unerwartet: {other:?}"),
    }
    assert!(matches!(events.first(), Some(UpdateEvent::Connecting)));
    assert!(events.iter().any(|e| matches!(e, UpdateEvent::Verifying)));
    assert!(events.iter().any(|e| matches!(e, UpdateEvent::Downloading { file, .. } if file == "hashes-1.hashes")));
    assert!(matches!(events.last(), Some(UpdateEvent::Installing)));

    let db = SignatureDb::load_for(&env.paths);
    let feed = db.info().feed.as_ref().expect("Feed muss geladen sein");
    assert_eq!((feed.version, feed.rules, feed.hashes, feed.files), (2026121501, 1, 50, 2));
    assert_eq!(feed.key_label, "Test-Herausgeber");
    assert!(db.info().warnings.is_empty(), "{:?}", db.info().warnings);
    assert_eq!(&*db.lookup_hash(&hashing::sha256(b"a-7")).expect("Hash aus dem Feed").name, "Test-Liste a");
    assert!(db.scan(b"xx FEED-TEST-MARKER-123 yy", FileKind::Text, 30).iter().any(|h| &*h.name == "Test.Feed.Rule"));
    assert!(db.lookup_hash(&hashing::sha256(b"unbekannt")).is_none());

    let st = status(&env.paths);
    assert!(st.enabled() && st.state.last_error.is_none() && st.state.last_success.is_some() && st.state.installed_at.is_some());
    assert_eq!(st.installed.unwrap().files, 2);
    assert_eq!(format_version(2026121501), "2026-12-15 #01");
}

#[test]
fn only_changed_files_are_downloaded_over_http() {
    let env = Env::new();
    let out = env.publish("pub", &[("rules.json", RULES), ("hashes-1.hashes", &hash_list(300, "a"))], 2026121501);
    let server = serve_dir(out.clone());
    let src = HttpSource::new(&format!("{}/", server.base)).unwrap();

    let (result, events) = env.run(&src, UpdateOptions::default());
    assert!(matches!(result, Ok(UpdateOutcome::Installed { files_downloaded: 2, .. })));
    // Fortschritt reicht bis zur Gesamtgröße
    let last =
        events.iter().rev().find_map(|e| if let UpdateEvent::Downloading { done, total, .. } = e { Some((*done, *total)) } else { None }).unwrap();
    assert_eq!(last.0, last.1);
    let log_len = server.log.lock().unwrap().len();
    assert_eq!(log_len, 4, "Manifest, Signatur und zwei Dateien: {:?}", server.log.lock().unwrap());

    // gleiche Version: nur Manifest und Signatur
    let (result, _) = env.run(&src, UpdateOptions::default());
    assert!(matches!(result, Ok(UpdateOutcome::UpToDate { version: 2026121501 })));
    assert_eq!(server.log.lock().unwrap().len(), log_len + 2);

    // neue Version: Regeln gleich, Hash-Datei neu → genau eine Datei
    let out2 = env.publish("pub", &[("rules.json", RULES), ("hashes-2.hashes", &hash_list(40, "b"))], 2026121502);
    assert_eq!(out2, out, "wird in dieselbe Ausgabe veröffentlicht");
    assert!(!out.join("hashes-1.hashes.gz").exists() && !out.join("hashes-1.hashes").exists(), "veraltete Datei muss aufgeräumt sein");
    let before = server.log.lock().unwrap().len();
    let (result, _) = env.run(&src, UpdateOptions::default());
    match result.unwrap() {
        UpdateOutcome::Installed { from: Some(2026121501), to: 2026121502, files_downloaded: 1, hashes: 40, rules: 1, .. } => {}
        other => panic!("unerwartet: {other:?}"),
    }
    assert_eq!(server.log.lock().unwrap().len(), before + 3);
    let db = SignatureDb::load_for(&env.paths);
    assert!(db.lookup_hash(&hashing::sha256(b"b-3")).is_some());
    assert!(db.lookup_hash(&hashing::sha256(b"a-3")).is_none(), "alte Hashes sind nicht mehr aktiv");
    assert!(status(&env.paths).has_previous);
}

#[test]
fn check_only_installs_nothing() {
    let env = Env::new();
    let out = env.publish("pub", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    let (result, _) = env.run(&DirSource::new(&out), UpdateOptions { check_only: true, ..Default::default() });
    assert!(matches!(result, Ok(UpdateOutcome::Available { version: 2026121501, files: 1, .. })));
    assert_eq!(env.installed_version(), None);
    assert!(!env.paths.feed_dir().join("current").exists());
}

#[test]
fn rollback_attacks_are_refused() {
    let env = Env::new();
    let new = env.publish("neu", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121505);
    let old = env.publish("alt", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121504);
    assert!(env.run(&DirSource::new(&new), UpdateOptions::default()).0.is_ok());
    let (result, _) = env.run(&DirSource::new(&old), UpdateOptions { force: true, ..Default::default() });
    assert!(matches!(result, Err(UpdateError::Rollback { offered: 2026121504, installed: 2026121505 })), "{result:?}");
    assert_eq!(env.installed_version(), Some(2026121505));
    assert!(status(&env.paths).state.last_error.unwrap().contains("Rückstufung"));
}

#[test]
fn expired_and_future_manifests_are_refused() {
    let env = Env::new();
    let now = crate::journal::now_ts();
    let expired = env.publish_with(
        "alt",
        &[("hashes-1.hashes", &hash_list(5, "a"))],
        PackOptions { now: now - 30 * 86_400, valid_days: 14, ..PackOptions::default() },
    );
    assert!(matches!(env.run(&DirSource::new(&expired), UpdateOptions::default()).0, Err(UpdateError::Expired(_))));
    let future = env.publish_with(
        "zukunft",
        &[("hashes-1.hashes", &hash_list(5, "a"))],
        PackOptions { now: now + 30 * 86_400, valid_days: 14, ..PackOptions::default() },
    );
    assert!(matches!(env.run(&DirSource::new(&future), UpdateOptions::default()).0, Err(UpdateError::BadManifest(_))));
    let too_new =
        env.publish_with("neuer", &[("hashes-1.hashes", &hash_list(5, "a"))], PackOptions { min_engine: "99.0.0".into(), ..PackOptions::default() });
    assert!(matches!(env.run(&DirSource::new(&too_new), UpdateOptions::default()).0, Err(UpdateError::EngineTooOld(_))));
    assert_eq!(env.installed_version(), None);
}

#[test]
fn tampering_is_rejected_and_leaves_no_traces() {
    let env = Env::new();
    let out = env.publish("pub", &[("rules.json", RULES), ("hashes-1.hashes", &hash_list(400, "a"))], 2026121501);
    let hashes_gz = out.join("hashes-1.hashes.gz");
    assert!(hashes_gz.exists(), "größere Dateien werden komprimiert");

    // 1) ein Bit in der Datei
    let mut bytes = std::fs::read(&hashes_gz).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0x01;
    std::fs::write(&hashes_gz, &bytes).unwrap();
    let (result, _) = env.run(&DirSource::new(&out), UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::HashMismatch(_))), "{result:?}");
    assert!(!env.paths.feed_dir().join("current").exists());
    assert!(!env.paths.feed_dir().join("staging").exists(), "Arbeitsordner muss aufgeräumt werden");
    assert!(!env.paths.feed_dir().join("update.lock").exists());
    assert!(status(&env.paths).state.last_error.unwrap().contains("hashes-1.hashes"));

    // 2) Manifest nach dem Signieren verändert (z. B. andere Prüfsumme eingeschmuggelt)
    let out = env.publish("pub2", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    let manifest = std::fs::read_to_string(out.join(MANIFEST_FILE)).unwrap();
    std::fs::write(out.join(MANIFEST_FILE), manifest.replace("2026121501", "2026121599")).unwrap();
    assert!(matches!(env.run(&DirSource::new(&out), UpdateOptions::default()).0, Err(UpdateError::BadSignature(_))));

    // 3) fehlende Signatur
    std::fs::remove_file(out.join(SIGNATURE_FILE)).unwrap();
    assert!(matches!(env.run(&DirSource::new(&out), UpdateOptions::default()).0, Err(UpdateError::Source(_))));
    assert_eq!(env.installed_version(), None);
}

#[test]
fn foreign_signers_and_missing_keys_are_refused() {
    let env = Env::new();
    let out = env.publish("pub", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    // Angreifer signiert dasselbe Paket mit eigenem Schlüssel
    let attacker = crypto::generate_signing_key().unwrap();
    let manifest = std::fs::read(out.join(MANIFEST_FILE)).unwrap();
    std::fs::write(out.join(SIGNATURE_FILE), serde_json::to_vec(&crypto::sign_manifest(&attacker, &manifest)).unwrap()).unwrap();
    assert!(matches!(env.run(&DirSource::new(&out), UpdateOptions::default()).0, Err(UpdateError::UnknownKey(_))));

    // ohne jeden Schlüssel: keine Updates, kein Netzwerkzugriff
    let blank = Env::new();
    std::fs::remove_file(blank.paths.trusted_keys_file()).unwrap();
    let server = TestServer::start(|_| Reply::status(500));
    let src = HttpSource::new(&format!("{}/", server.base)).unwrap();
    let (result, _) = blank.run(&src, UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::NoTrustedKeys)));
    assert_eq!(server.hits.load(Ordering::SeqCst), 0);
}

#[test]
fn cancel_leaves_everything_as_it_was() {
    let env = Env::new();
    let out = env.publish("pub", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    let trust = TrustStore::load(&env.paths);
    let cancel = AtomicBool::new(true);
    let result = run_update(&env.paths, &trust, &DirSource::new(&out), UpdateOptions::default(), &cancel, &mut |_| {});
    assert!(matches!(result, Err(UpdateError::Cancelled)));
    assert_eq!(env.installed_version(), None);
    assert!(status(&env.paths).state.last_error.is_none(), "Abbruch ist kein Fehler");
}

#[test]
fn rollback_restores_the_previous_package_and_blocks_the_bad_one() {
    let env = Env::new();
    let v1 = env.publish("v1", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    let v2 = env.publish("v2", &[("hashes-2.hashes", &hash_list(10, "b"))], 2026121502);
    assert!(env.run(&DirSource::new(&v1), UpdateOptions::default()).0.is_ok());
    assert!(env.run(&DirSource::new(&v2), UpdateOptions::default()).0.is_ok());
    assert!(matches!(rollback(&DataPaths::at(env.paths.root().join("leer"))), Err(UpdateError::NothingToRollBack)));

    assert_eq!(rollback(&env.paths).unwrap(), 2026121502);
    assert_eq!(env.installed_version(), Some(2026121501));
    let db = SignatureDb::load_for(&env.paths);
    assert!(db.lookup_hash(&hashing::sha256(b"a-1")).is_some() && db.lookup_hash(&hashing::sha256(b"b-1")).is_none());

    // Die zurückgesetzte Version wird nicht sofort wieder installiert …
    let (result, _) = env.run(&DirSource::new(&v2), UpdateOptions::default());
    assert!(matches!(result, Ok(UpdateOutcome::Skipped { version: 2026121502 })), "{result:?}");
    assert_eq!(env.installed_version(), Some(2026121501));
    // … außer auf ausdrücklichen Wunsch.
    let (result, _) = env.run(&DirSource::new(&v2), UpdateOptions { force: true, ..Default::default() });
    assert!(matches!(result, Ok(UpdateOutcome::Installed { from: Some(2026121501), to: 2026121502, .. })), "{result:?}");
    // Eine neuere Version geht immer.
    let v3 = env.publish("v3", &[("hashes-3.hashes", &hash_list(10, "c"))], 2026121503);
    assert!(matches!(env.run(&DirSource::new(&v3), UpdateOptions::default()).0, Ok(UpdateOutcome::Installed { to: 2026121503, .. })));
}

#[test]
fn a_package_cannot_whitelist_the_test_file() {
    let env = Env::new();
    let eicar_sha = hashing::to_hex(&hashing::sha256(crate::testfiles::eicar().as_bytes()));
    let evil = format!(r#"{{"name":"Freigabe","allow":[{{"sha256":"{eicar_sha}"}}]}}"#);
    let out = env.publish("pub", &[("allow.json", &evil)], 2026121501);
    let (result, _) = env.run(&DirSource::new(&out), UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::Validation(ref m)) if m.contains("EICAR")), "{result:?}");
    assert_eq!(env.installed_version(), None);
}

#[test]
fn shrinking_packages_need_force() {
    let env = Env::new();
    let big = env.publish("gross", &[("hashes-1.hashes", &hash_list(20_000, "a"))], 2026121501); // > 1 MiB Text
    let small = env.publish("klein", &[("hashes-2.hashes", &hash_list(10, "b"))], 2026121502);
    assert!(env.run(&DirSource::new(&big), UpdateOptions::default()).0.is_ok());
    let (result, _) = env.run(&DirSource::new(&small), UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::Validation(_))), "{result:?}");
    assert_eq!(env.installed_version(), Some(2026121501));
    assert!(env.run(&DirSource::new(&small), UpdateOptions { force: true, ..Default::default() }).0.is_ok());
    assert_eq!(env.installed_version(), Some(2026121502));
}

#[test]
fn broken_rule_files_are_not_installed() {
    let env = Env::new();
    // Hand-signiertes Paket mit ungültigem JSON, das den Paketbauer umgeht
    let out = env.path("kaputt");
    std::fs::create_dir_all(&out).unwrap();
    let content = b"{das ist kein json";
    let sha = hashing::to_hex(&hashing::sha256(content));
    let manifest = format!(
        r#"{{"format":1,"name":"X","channel":"stable","version":5,"created":{},"files":[{{"name":"r.json","kind":"rules","sha256":"{sha}","size":{},"compression":"none","raw_sha256":"{sha}","raw_size":{}}}]}}"#,
        crate::journal::now_ts(),
        content.len(),
        content.len()
    );
    std::fs::write(out.join("r.json"), content).unwrap();
    std::fs::write(out.join(MANIFEST_FILE), &manifest).unwrap();
    std::fs::write(out.join(SIGNATURE_FILE), serde_json::to_vec(&crypto::sign_manifest(&env.key, manifest.as_bytes())).unwrap()).unwrap();
    let (result, _) = env.run(&DirSource::new(&out), UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::Validation(_))), "{result:?}");
    assert_eq!(env.installed_version(), None);
}

#[test]
fn decompression_bombs_are_capped() {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    std::io::Write::write_all(&mut enc, &vec![0u8; 8 << 20]).unwrap();
    let gz = enc.finish().unwrap();
    assert!(gz.len() < 20_000, "Nullen komprimieren extrem gut");
    let mut out = Vec::new();
    let result = gunzip_into(&gz[..], &mut out, 1000, &[0u8; 32], "bombe", &AtomicBool::new(false));
    assert!(matches!(result, Err(UpdateError::TooLarge(_))));
    assert!(out.len() <= 1000 + 64 * 1024, "es darf nicht weit über die Grenze geschrieben werden");
    // kaputte gzip-Daten
    assert!(gunzip_into(&b"kein gzip"[..], &mut Vec::new(), 100, &[0u8; 32], "x", &AtomicBool::new(false)).is_err());
}

#[test]
fn pack_builder_rules() {
    let env = Env::new();
    let trust = TrustStore::load(&env.paths);
    let out = env.publish_with("pub", &[("rules.json", RULES), ("hashes-1.hashes", &hash_list(3, "a"))], PackOptions::default());
    let first = verify_pack(&out, &trust).unwrap().manifest.version;
    // am selben Tag zählt die laufende Nummer hoch
    env.publish_with("pub", &[("rules.json", RULES), ("hashes-1.hashes", &hash_list(3, "a"))], PackOptions::default());
    assert_eq!(verify_pack(&out, &trust).unwrap().manifest.version, first + 1);

    let input = env.path("input-fehler");
    std::fs::create_dir_all(&input).unwrap();
    let build = |out: &str| build_pack(&input, &env.path(out), &env.key, &PackOptions::default());
    assert!(build("o1").is_err(), "leerer Ordner");
    std::fs::write(input.join("leer.hashes"), "# nur ein Kommentar\n").unwrap();
    assert!(build("o2").is_err(), "Liste ohne Hashes");
    std::fs::remove_file(input.join("leer.hashes")).unwrap();
    std::fs::write(input.join("kaputt.json"), "{nope").unwrap();
    assert!(build("o3").is_err(), "ungültiges JSON");
    std::fs::write(input.join("kaputt.json"), r#"{"rules":[{"name":"zu kurz","strings":[{"kind":"ascii","pattern":"ab"}]}]}"#).unwrap();
    assert!(build("o4").is_err(), "fehlerhafte Regel");
    std::fs::remove_file(input.join("kaputt.json")).unwrap();
    // (reservierte Windows-Gerätenamen wie NUL.json lassen sich dort gar nicht als Datei anlegen;
    // die Namensregel dafür prüft der Manifest-Test)
    std::fs::write(input.join("unsicherer name.json"), RULES).unwrap();
    assert!(build("o5").is_err(), "unzulässiger Name");
    std::fs::remove_file(input.join("unsicherer name.json")).unwrap();
    std::fs::write(input.join("notizen.txt"), "wird ignoriert").unwrap();
    std::fs::write(input.join("ok.json"), RULES).unwrap();
    assert_eq!(build("o6").unwrap().manifest.files.len(), 1);

    // Fremder Schlüssel in der Vertrauensliste → Prüfung schlägt fehl
    let other = TrustStore::from_keys(vec![crypto::TrustedKey::new("x", crypto::generate_signing_key().unwrap().verifying_key(), false)]);
    assert!(matches!(verify_pack(&out, &other), Err(UpdateError::UnknownKey(_))));
}

#[test]
fn concurrent_updates_are_serialized() {
    let env = Env::new();
    let out = env.publish("pub", &[("hashes-1.hashes", &hash_list(10, "a"))], 2026121501);
    let _held = super::store::FeedStore::new(&env.paths).lock().unwrap();
    let (result, _) = env.run(&DirSource::new(&out), UpdateOptions::default());
    assert!(matches!(result, Err(UpdateError::Busy)));
}

#[allow(dead_code)]
fn _unused(_: &Path) {}
