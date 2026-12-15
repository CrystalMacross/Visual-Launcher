//! Ende-zu-Ende-Test der Update-Kette mit der echten CLI: Schlüssel erzeugen, Paket bauen und
//! signieren, einem Herausgeber vertrauen, installieren, damit scannen, manipulierte Pakete ablehnen.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Cli {
    data: PathBuf,
}

impl Cli {
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_sentinel-cli"))
            .arg("--data-dir")
            .arg(&self.data)
            .args(args)
            .env_remove("SENTINEL_SIGNING_KEY")
            .output()
            .expect("CLI startet")
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?} schlug fehl ({:?}):\n{}\n{}", out.status.code(), text(&out.stdout), text(&out.stderr));
        text(&out.stdout)
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn path_str(p: &Path) -> &str {
    p.to_str().expect("UTF-8-Pfad")
}

#[test]
fn signed_update_roundtrip_with_the_real_binary() {
    let tmp = tempfile::tempdir().unwrap();
    let cli = Cli { data: tmp.path().join("data") };
    let (input, out, key) = (tmp.path().join("in"), tmp.path().join("out"), tmp.path().join("signing.key"));
    std::fs::create_dir_all(&input).unwrap();

    // Herausgeber: Schlüssel erzeugen und ein Paket mit einer harmlosen "Probe" bauen
    cli.ok(&["pack", "keygen", "--out", path_str(&key)]);
    assert!(!cli.run(&["pack", "keygen", "--out", path_str(&key)]).status.success(), "vorhandene Schlüsseldatei darf nie überschrieben werden");
    let public = text(&cli.run(&["pack", "pubkey", path_str(&key)]).stdout).trim().to_string();
    assert_eq!(public.len(), 44, "Base64 von 32 Bytes: {public}");

    let sample = tmp.path().join("probe.bin");
    std::fs::write(&sample, "Sentinel-Testprobe, harmlos\n").unwrap();
    let hash = text(&cli.run(&["hash", path_str(&sample)]).stdout).split_whitespace().next().unwrap().to_string();
    std::fs::write(input.join("hashes-test.hashes"), format!("# name: Test.Update.Probe\n{hash}\n")).unwrap();
    cli.ok(&["pack", "build", "--key", path_str(&key), "--input", path_str(&input), "--out", path_str(&out)]);
    cli.ok(&["pack", "verify", path_str(&out), "--key", &public]);

    // Anwender ohne Schlüssel: kein Update, kein Fund
    let before = cli.run(&["update", "--url", path_str(&out)]);
    assert!(before.status.success() && text(&before.stderr).contains("kein Signaturschlüssel"), "{}", text(&before.stderr));
    assert_eq!(cli.run(&["scan", path_str(&sample)]).status.code(), Some(0));

    // Vertrauen, prüfen, installieren
    cli.ok(&["update", "trust", &public, "--label", "Test"]);
    assert_eq!(cli.run(&["update", "--check", "--url", path_str(&out)]).status.code(), Some(3), "Update verfügbar");
    assert!(cli.ok(&["update", "--url", path_str(&out)]).contains("installiert"));
    assert!(cli.ok(&["update", "--url", path_str(&out)]).contains("aktuell"));
    assert!(cli.ok(&["update", "status"]).contains("Version"));
    assert_eq!(cli.run(&["scan", path_str(&sample)]).status.code(), Some(1), "Hash aus dem signierten Paket muss erkannt werden");

    // Angriffe: verändertes Manifest, fremder Schlüssel, Rückstufung – nichts davon darf etwas ändern
    let evil = tmp.path().join("evil");
    copy_dir(&out, &evil);
    let manifest = std::fs::read_to_string(evil.join("manifest.json")).unwrap();
    let version = manifest.split("\"version\":").nth(1).unwrap().split(',').next().unwrap().trim().to_string();
    std::fs::write(evil.join("manifest.json"), manifest.replace(&version, &(version.parse::<u64>().unwrap() + 50).to_string())).unwrap();
    let r = cli.run(&["update", "--url", path_str(&evil)]);
    assert_eq!(r.status.code(), Some(2));
    assert!(text(&r.stderr).contains("Signatur"), "{}", text(&r.stderr));

    let other_key = tmp.path().join("other.key");
    cli.ok(&["pack", "keygen", "--out", path_str(&other_key)]);
    let forged = tmp.path().join("forged");
    cli.ok(&["pack", "build", "--key", path_str(&other_key), "--input", path_str(&input), "--out", path_str(&forged), "--version", "2099010101"]);
    let r = cli.run(&["update", "--url", path_str(&forged)]);
    assert_eq!(r.status.code(), Some(2));
    assert!(text(&r.stderr).contains("unbekannten Schlüssel"), "{}", text(&r.stderr));

    let old = tmp.path().join("old");
    cli.ok(&["pack", "build", "--key", path_str(&key), "--input", path_str(&input), "--out", path_str(&old), "--version", "2000010101"]);
    let r = cli.run(&["update", "--url", path_str(&old)]);
    assert_eq!(r.status.code(), Some(2));
    assert!(text(&r.stderr).contains("Rückstufung"), "{}", text(&r.stderr));

    // Schlüssel entziehen: das installierte Paket zählt nicht mehr
    let id = text(&cli.run(&["update", "keys"]).stdout).split_whitespace().next().unwrap().to_string();
    cli.ok(&["update", "untrust", &id]);
    assert_eq!(cli.run(&["scan", path_str(&sample)]).status.code(), Some(0), "ohne vertrauten Schlüssel wird das Paket nicht mehr geladen");
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
    }
}
