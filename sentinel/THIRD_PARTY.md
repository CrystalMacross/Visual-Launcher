# Drittanbieter-Komponenten

| Komponente | Verwendung | Lizenz |
|---|---|---|
| [Inter](https://rsms.me/inter/) (Teilmenge: Regular, SemiBold, Display SemiBold) | Schrift der Oberfläche, eingebettet in `crates/sentinel-gui/assets/fonts/` | SIL Open Font License 1.1 (Text: `assets/fonts/OFL-and-license.txt`) |
| [Phosphor Icons](https://phosphoricons.com/) über [`egui-phosphor`](https://crates.io/crates/egui-phosphor) | Symbole der Oberfläche | MIT |
| [egui / eframe](https://github.com/emilk/egui) | GUI-Framework | MIT oder Apache-2.0 |
| [ureq](https://crates.io/crates/ureq), [rustls](https://crates.io/crates/rustls) mit [aws-lc-rs](https://crates.io/crates/aws-lc-rs) (AWS-LC), [rustls-webpki](https://crates.io/crates/rustls-webpki) | HTTPS-Abruf von Signatur-Updates und Feeds | MIT oder Apache-2.0 · Apache-2.0/ISC/MIT · ISC und Apache-2.0/ISC (AWS-LC zusätzlich OpenSSL- und BSD-3-Clause-Anteile) |
| [webpki-roots](https://crates.io/crates/webpki-roots) | Mozilla-Wurzelzertifikate für HTTPS (Daten des CCADB) | CDLA-Permissive-2.0 |
| [ed25519-dalek](https://crates.io/crates/ed25519-dalek) / curve25519-dalek | Ed25519-Signaturen der Update-Pakete | BSD-3-Clause |
| [flate2](https://crates.io/crates/flate2) mit miniz_oxide | gzip in Update-Paketen und Feeds | MIT oder Apache-2.0 (miniz_oxide zusätzlich Zlib) |
| weitere Rust-Crates (goblin, zip, cfb, aho-corasick, notify, chacha20poly1305, sysinfo, walkdir, …) | Scan-Engine und CLI | jeweils MIT und/oder Apache-2.0 – siehe `Cargo.lock` und die Crate-Metadaten |

Die Voreinstellung „MalwareBazaar“ verweist auf die öffentliche Hash-Liste von [abuse.ch](https://bazaar.abuse.ch/) (gemeinfrei, CC0); es werden keine Daten
mitgeliefert, sondern nur auf ausdrücklichen Wunsch abgerufen.

Sentinel enthält **keine** Signaturen oder Samples echter Schadsoftware. Die einzigen „Funde“ in den Tests sind die
harmlose EICAR-Testdatei (wird zur Laufzeit zusammengesetzt) und synthetische Beispieltexte.
