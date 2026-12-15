# Drittanbieter-Komponenten

| Komponente | Verwendung | Lizenz |
|---|---|---|
| [Inter](https://rsms.me/inter/) (Teilmenge: Regular, SemiBold, Display SemiBold) | Schrift der Oberfläche, eingebettet in `crates/sentinel-gui/assets/fonts/` | SIL Open Font License 1.1 (Text: `assets/fonts/OFL-and-license.txt`) |
| [Phosphor Icons](https://phosphoricons.com/) über [`egui-phosphor`](https://crates.io/crates/egui-phosphor) | Symbole der Oberfläche | MIT |
| [egui / eframe](https://github.com/emilk/egui) | GUI-Framework | MIT oder Apache-2.0 |
| weitere Rust-Crates (goblin, zip, cfb, aho-corasick, notify, chacha20poly1305, sysinfo, walkdir, …) | Scan-Engine und CLI | jeweils MIT und/oder Apache-2.0 – siehe `Cargo.lock` und die Crate-Metadaten |

Sentinel enthält **keine** Signaturen oder Samples echter Schadsoftware. Die einzigen „Funde“ in den Tests sind die
harmlose EICAR-Testdatei (wird zur Laufzeit zusammengesetzt) und synthetische Beispieltexte.
