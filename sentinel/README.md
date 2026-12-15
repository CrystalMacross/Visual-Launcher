# Sentinel – Antivirus-Prototyp in Rust

Ein Endpoint-Schutz-Prototyp nach dem Plan in [`docs/ANTIVIRUS_PLAN.md`](../docs/ANTIVIRUS_PLAN.md):
eine plattformunabhängige **Scan-Engine**, eine **Kommandozeile** und eine **grafische Oberfläche im „Liquid Glass“-Stil**
(Apple iOS 26) – alles in Rust, ohne Web-Technik.

<p align="center">
  <img src="docs/screenshots/uebersicht.jpg" width="49%" alt="Übersicht – Gerät geschützt">
  <img src="docs/screenshots/aktion-erforderlich.jpg" width="49%" alt="Übersicht – Aktion erforderlich">
</p>
<p align="center">
  <img src="docs/screenshots/scan-ergebnisse.jpg" width="49%" alt="Scan-Ergebnisse">
  <img src="docs/screenshots/scan-laeuft.jpg" width="49%" alt="Laufender Scan">
</p>
<p align="center">
  <img src="docs/screenshots/quarantaene.jpg" width="49%" alt="Quarantäne">
  <img src="docs/screenshots/einstellungen.jpg" width="49%" alt="Einstellungen">
</p>

> **Ehrlicher Stand:** Das ist ein **Prototyp**, kein Ersatz für Malwarebytes, Defender & Co. Es fehlen Kernel-Treiber,
> Cloud-Reputation, Entpacker/Emulator und vor allem eine laufend gepflegte Signaturdatenbank. Details unter
> [Grenzen](#grenzen). Setze Sentinel zusätzlich zu – nicht anstelle von – einem etablierten Virenschutz ein.

---

## Funktionen

| Bereich | Umsetzung im Prototyp |
|---|---|
| **Hash-Signaturen** | SHA-256-Datenbank; Import öffentlicher Listen (z. B. MalwareBazaar-Export) als `*.hashes` |
| **Muster-Regeln** | JSON-Regeln mit Hex-Wildcards (`??`), ASCII/UTF-16/ohne Groß-Kleinschreibung, Bedingungen (`any`/`all`/`at_least_N`), Dateityp- und Größenfilter; ein Aho-Corasick-Durchlauf für alle Regeln |
| **Heuristik** | Punktesystem je Dateityp: **PE** (Packer, W+X-Abschnitte, Entropie, Einstiegspunkt, Imports wie Prozess-Injektion/Keylogger/Downloader, Overlay, Signatur-Präsenz), **ELF**, **PowerShell/Batch/VBS/JS/HTA/Shell/Python/PHP/ASP**, **Office-Makros** (VBA wird entpackt, MS-OVBA), **PDF**, **LNK**, Dateiname-Tarnung (doppelte Endung, RTLO, Programm als „.jpg“) |
| **Archive** | ZIP und OOXML (`.docx` …) rekursiv, mit Schutz vor Zip-Bomben (Tiefe, Einträge, Einzel-/Gesamtgröße) |
| **Scan-Arten** | Schnellscan (Prozesse, Autostart, Downloads/Desktop/Temp …), Vollscan, benutzerdefiniert (auch per Drag & Drop); parallel, mit **Pause** und **Abbrechen** |
| **Echtzeitschutz** | Dateiwächter im User-Mode (`notify`): scannt neue/geänderte Dateien, sobald sie fertig geschrieben sind; isoliert auf Wunsch eindeutig schädliche Funde automatisch (Verdächtiges wird nur gemeldet) |
| **Quarantäne** | XChaCha20-Poly1305, 1-MiB-Blöcke, manipulationssicher (Abschneiden/Verändern wird erkannt); Wiederherstellen überschreibt nie |
| **Selbstschutz** | Das eigene Programm und der Datenordner werden nie gemeldet/isoliert; Erkennungsmuster liegen im Binary nur verschleiert, sonst würde sich Sentinel selbst melden |
| **Robustheit** | Parser-Panics werden pro Datei abgefangen; defekte Regeln werden übersprungen (Warnung) statt den Start zu verhindern |
| **GUI** | Übersicht, Scan, Echtzeitschutz, Quarantäne, Protokoll, Einstellungen; Ausnahmen, dauerhaftes Zulassen per Hash, Toasts, Bestätigungsdialoge |

### Das Liquid-Glass-Design

egui kennt weder Hintergrundunschärfe noch Verlaufsstriche. Der Look entsteht deshalb aus eigenen Meshes
(`crates/sentinel-gui/src/glass.rs`):

* **Rim-Light** – ein schmales Band entlang der Kontur, dessen Helligkeit vom Winkel zur Lichtquelle (oben links) abhängt:
  helle Ecken oben links, schwächer unten rechts, mit leichtem Farbsaum.
* **Sheen & inneres Leuchten** – Glanz am oberen Rand und eine weiche Innenkante vermitteln die Dicke des Glases.
* **Schatten** – weiter Schatten plus Kontaktschatten.
* **Lebendiger Hintergrund** – ein klein berechnetes, von der GPU weich hochskaliertes Farbfeld; die **Stimmung folgt dem
  Schutzstatus** (ruhig = bunt, Scan = blau, Alarm = rot/orange).
* **Fluide Elemente** – gleitende Auswahl in Navigation und Segmenten, Schalter mit wachsendem Glas-Daumen, Buttons
  mit Druck-/Hover-Animation, Zähler laufen hoch.
* Schrift: **Inter** (eingebettet), Symbole: **Phosphor**.

Mit `Einstellungen → Animationen reduzieren` steht der Hintergrund still (spart Akku).

---

## Starten

Voraussetzung: **Rust 1.95 oder neuer** ([rustup.rs](https://rustup.rs)).

```bash
cd sentinel
cargo run --release -p sentinel-gui        # grafische Oberfläche
cargo run --release -p sentinel-cli -- --help
```

### Windows

```powershell
cargo build --release -p sentinel-gui -p sentinel-cli
# → target\release\sentinel-gui.exe (ohne Konsolenfenster) und sentinel-cli.exe
```

Ohne eigenen Build: Im GitHub-Workflow [`sentinel-ci.yml`](../.github/workflows/sentinel-ci.yml) liefert **„Run workflow“**
(oder ein Tag `sentinel-v…`) die Dateien als Artefakt `sentinel-windows` (`Sentinel.exe`, `sentinel-cli.exe`).

* **Eigenständig:** Die Programme sind 64-Bit, brauchen keine zusätzliche Laufzeit und importieren nur Windows-Systembibliotheken.
* **Daten:** `%LOCALAPPDATA%\Sentinel` (Einstellungen, Quarantäne, Protokoll, `crash.log`).
* **OpenGL 3.3** wird benötigt (jede GPU der letzten Jahre). In virtuellen Maschinen oder Remote-Sitzungen kann das fehlen –
  dann zeigt Sentinel einen Fehlerdialog statt stumm zu schließen und schreibt `crash.log`.
* **Nicht signiert:** Beim ersten Start warnt SmartScreen; andere Virenscanner können eine unbekannte, unsignierte Datei
  vorsichtig einstufen. Code-Signierung steht auf der Roadmap. Die ausgelieferten Programme enthalten bewusst weder
  Klartext-Erkennungsmuster noch die EICAR-Zeichenfolge noch Demo-Schadtexte (siehe „Windows geprüft“).

Linux: Zur Laufzeit werden `libxkbcommon-x11` (X11) bzw. Wayland-Bibliotheken und OpenGL benötigt, z. B. unter Ubuntu
`sudo apt install libxkbcommon-x11-0 libgl1`.

### Ausprobieren

In der Oberfläche unter **Scan → „Erkennung ausprobieren“** wird eine harmlose Testdatei erzeugt und geprüft. Oder per CLI:

```bash
sentinel-cli testfile /tmp/test.com            # EICAR
sentinel-cli testfile /tmp/test.txt --sentinel # eigene Testdatei (löst keine fremden Scanner aus)
sentinel-cli scan /tmp -v --quarantine
sentinel-cli quarantine list
```

Für Screenshots und Vorführungen gibt es einen Demo-Modus, der nur mit dem Cargo-Feature `demo` gebaut wird (er enthält
Beispiel-Schadtexte, die in ausgelieferten Programmen nichts verloren haben):

```bash
cargo run --release -p sentinel-gui --features demo -- --data-dir /tmp/sentinel-demo --demo
```

Er legt Beispieldateien an und scannt sie mit der echten Engine. Weitere Entwickler-Optionen: `--page <Seite>`, `--start-scan <Pfad>`, `--size 1240x800`.

---

## Kommandozeile

```text
sentinel-cli scan [PFADE…] [--quick | --full] [--quarantine] [--level low|normal|high|off]
                  [--no-archives] [--exclude MUSTER]… [--json] [-v]
sentinel-cli watch [ORDNER…] [--quarantine]       # Echtzeitschutz im Terminal
sentinel-cli quarantine list | restore <ID> [--to PFAD] | delete <ID> | clear
sentinel-cli sigs info | import <DATEI> [--name NAME] [--category trojan]
sentinel-cli hash <DATEI>
```

Exit-Codes wie bei `clamscan`: `0` nichts gefunden, `1` Bedrohung gefunden, `2` Fehler.

---

## Eigene Signaturen

Dateien im Signaturordner (Einstellungen → Signaturen → „Ordner öffnen“) werden beim Start bzw. über „Neu laden“ geladen.

**Hash-Liste** (`*.hashes`): ein SHA-256 pro Zeile; weitere Spalten/CSV werden ignoriert. Optional Kopfzeilen:

```text
# name: MalwareBazaar (recent)
# category: trojan
275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f
```

`sentinel-cli sigs import export.csv --name MalwareBazaar` normalisiert so eine Liste.

**Regeln** (`*.json`):

```json
{
  "name": "Meine Regeln",
  "rules": [{
    "name": "Generic.Beispiel",
    "category": "script",
    "verdict": "suspicious",
    "condition": "at_least_2",
    "file_types": ["script", "text"],
    "max_size": 1048576,
    "strings": [
      { "kind": "nocase", "pattern": "download-and-run" },
      { "kind": "hex",    "pattern": "4D 5A ?? ?? 50 45", "at_start": true },
      { "kind": "wide",   "pattern": "UTF-16-Text" },
      { "kind": "ascii",  "pattern_b64": "SGFsbG8gV2VsdA==" }
    ]
  }]
}
```

`pattern_b64` (Base64) hält Regeldateien frei von Klartext-Mustern – so melden andere Scanner die Datei nicht als Schadsoftware.
Die eingebauten Regeln nutzen das.

---

## Aufbau

```text
sentinel/
├─ crates/sentinel-engine/   Scan-Kern (keine UI-Abhängigkeit)
│   ├─ signatures.rs         Hash-/Muster-Datenbank, Aho-Corasick
│   ├─ heuristics/           pe · elf · script · office (MS-OVBA) · pdf/lnk · filename · strings
│   ├─ engine.rs · archive.rs   Pipeline je Datei, ZIP/OOXML
│   ├─ scanner.rs            Walker + Worker-Pool, Pause/Abbruch, Fortschritt
│   ├─ quarantine.rs · realtime.rs · journal.rs · targets.rs · config.rs
├─ crates/sentinel-cli/      Kommandozeile
└─ crates/sentinel-gui/      egui-App: glass.rs (Primitive) · widgets.rs · background.rs · pages/
```

Pipeline je Datei: **Hash-Treffer** → (sonst) **Muster-Regeln** → **Heuristik** → **Archiv-Einträge** (rekursiv) →
Verdikt aus Punktwert und Empfindlichkeit (`Niedrig` 65/110, `Normal` 50/90, `Hoch` 35/70 für verdächtig/schädlich).
Einzelne Merkmale reichen nie allein für „schädlich“; erst Kombinationen überschreiten die Schwellen.

---

## Tests und Qualität

```bash
cargo test --workspace      # 74 Tests
cargo clippy --workspace --all-targets
```

* PE-Heuristiken werden mit **synthetisch gebauten PE-Dateien** getestet (`heuristics/pe.rs → testutil`), Makro-Erkennung
  mit selbst gebauten OLE-Containern; der MS-OVBA-Dekompressor ist gegen eine unabhängige Referenzimplementierung (oletools) geprüft.
* **Fehlalarm-Kontrolle** an echten Daten: über 150.000 Dateien (`/usr`, `/etc`, `/var`, `/opt` inkl. großer
  JavaScript-Bundles, Python-Pakete, Systembibliotheken) ohne einen einzigen Fund. Dabei aufgefallene Fehlalarme (große
  JS-Bundles, Selbsterkennung der Muster im eigenen Binary) wurden behoben und sind durch Dichte-/Größenregeln bzw.
  Verschleierung abgesichert.
* Durchsatz auf 4 Kernen: etwa **3 GB / 65.000 Dateien in 17 s** (inklusive Hashing, Regeln und Heuristik).
* Die Windows- und macOS-Varianten wurden mit `cargo check --target x86_64-pc-windows-gnu` bzw. `aarch64-apple-darwin`
  typgeprüft; ausgeführt und getestet wurde bisher nur unter Linux.

---

## Windows geprüft

Entwickelt wurde unter Linux; die Windows-Variante wurde so abgesichert:

| Prüfung | Ergebnis |
|---|---|
| Cross-Build `x86_64-pc-windows-gnu` (Release) | `sentinel-gui.exe` 11,9 MB (Subsystem *Windows GUI*, kein Konsolenfenster), `sentinel-cli.exe` 3,0 MB (*Console*); ASLR, DEP und High-Entropy-ASLR aktiv; nur Systembibliotheken (`kernel32`, `user32`, `opengl32`, `gdi32`, …) |
| **Alle 73 Engine-Tests als Windows-Binary unter Wine** | bestanden – inkl. Quarantäne, Dateiwächter (`ReadDirectoryChangesW`), Prozessliste, Windows-Pfade und Ausnahmen |
| `sentinel-cli.exe` unter Wine | Testdatei → Scan → Fund → Quarantäne → Wiederherstellen; Schnellscan (Prozesse, Registry-Autostart, `%APPDATA%`, `%TEMP%`, …) und Vollscan über die Laufwerke |
| `sentinel-gui.exe` unter Wine | startet, rendert die Oberfläche per OpenGL, überwacht die Windows-Ordner, Scan → Fund → „Isolieren“ funktioniert |
| Fehlalarme auf **761 echten Windows-PE-Dateien** (637 MB, Wine-Systembibliotheken) | **0 Funde** auf „Normal“ und „Hoch“. Auf „Hoch“ fielen zuerst vier System-DLLs (`kernel32`, `kernelbase`, `wow64`, `msi`) knapp auf – API-Kombinationen zählen in DLLs seither nur noch etwa 40 % |
| Selbstscan der Windows-Programme (Stufe „Hoch“) | 0 Funde. Dabei fiel auf, dass der Demo-Modus Beispiel-Schadtexte im Klartext in die `.exe` legte und der EICAR-Text zusammenhängend im Binary stand – beides ist behoben (Demo nur per Feature, Texte verschleiert) |
| **GitHub Actions auf `windows-latest` (MSVC)** | **bestanden:** Tests, Release-Build und Selbsttest der echten `.exe` (`sentinel-cli.exe` erkennt die Testdatei, Exit-Code 1). Header-Prüfung: `sentinel-gui.exe` = *Windows GUI*, `sentinel-cli.exe` = *Console*, beide mit ASLR, DEP und High-Entropy-ASLR und **nur Windows-Systembibliotheken** – keine VC++-Laufzeit nötig (statische C-Laufzeit, siehe `.cargo/config.toml`). Tests laufen außerdem auf Ubuntu und macOS |

**Nicht geprüft:** die GUI auf einem *echten* Windows (sie wurde nur unter Wine gestartet; der CI-Runner hat keine Grafikkarte, deshalb
testet er nur die CLI), ein Rechner mit Defender/SmartScreen, DPI-/Mehrmonitor-Verhalten und das Verhalten unter Software-OpenGL.
Wine ist ein guter, aber kein vollständiger Ersatz für Windows.

---

## Grenzen

Was dieser Prototyp bewusst **nicht** kann (und der Plan für ein Produkt auf Malwarebytes-Niveau vorsieht):

* **Kein Kernel-Treiber.** Der Echtzeitschutz arbeitet im User-Mode und meldet Funde *nach* dem Schreiben; er kann den
  Start einer Datei nicht blockieren und schützt sich nicht gegen Beenden durch Schadsoftware (kein PPL/ELAM).
* **Keine Cloud-Reputation, kein Sandbox-/Telemetrie-Backend, kein ML-Modell.**
* **Kaum Signaturen.** Es werden nur Test-Regeln und generische Indikatoren mitgeliefert – keine Signaturen echter Familien.
  Für echten Nutzen musst du Hash-Listen importieren (und aktuell halten).
* **Keine Entpacker/Emulation** (UPX & Co. werden erkannt, nicht entpackt), nur ZIP/OOXML-Archive (kein RAR/7z/TAR),
  kein Speicher-/Registry-/Rootkit-Scan, keine Authenticode-Prüfung (nur „Signatur vorhanden“), kein AMSI-Provider,
  kein Web-Schutz.
* **Fehlalarme sind möglich**, besonders bei Entwickler- und Admin-Werkzeugen (Skripte mit Download-Befehlen,
  Sicherheitstools, gepackte Programme). Über „Zulassen“, Ausnahmen und die Empfindlichkeit lässt sich das steuern.
* Dieses Repository enthält Erkennungsregeln im Klartext (Quelltext, Tests). Andere Virenscanner können einzelne
  Dateien daraus melden – das sind dann Fehlalarme auf Quelltext. Beim Scannen des Repositorys durch Sentinel selbst
  melden die Testquellen ebenfalls ihre Testmuster.

## Roadmap (aus dem Plan)

1. Signatur-Feeds und Update-Mechanismus (signierte Deltas), YARA-X-Regeln
2. Weitere Archivformate, Authenticode-Prüfung, Unpacker für gängige Packer
3. Verhaltensüberwachung (ETW/AMSI), Web-Schutz, Ransomware-Rollback
4. Windows-Minifilter-Treiber + Schutzdienst, macOS Endpoint Security
5. Zertifizierungen (AV-TEST/AV-Comparatives), Microsoft-Virus-Initiative

Siehe [`THIRD_PARTY.md`](THIRD_PARTY.md) für Schrift-, Icon- und Bibliothekslizenzen.
