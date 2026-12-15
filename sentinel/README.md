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
| **Signatur-Updates** | Signierte Pakete (Ed25519): nur geänderte Dateien, Probe-Ladung vor dem Installieren, Schutz vor Rückstufung und eingefrorenen Quellen, „Vorherige Version“, Hintergrund-Aktualisierung. **Ohne eingerichteten Schlüssel kein Netzwerkverkehr** – siehe [Signatur-Updates und Feeds](#signatur-updates-und-feeds) |
| **Externe Feeds** | Öffentliche Hash-Listen (z. B. abuse.ch MalwareBazaar) per HTTPS mit bedingten Abfragen (ETag), optionalem API-Schlüssel; nur auf ausdrücklichen Wunsch |
| **Muster-Regeln** | JSON-Regeln mit Hex-Wildcards (`??`), ASCII/UTF-16/ohne Groß-Kleinschreibung, Bedingungen (`any`/`all`/`at_least_N`), Dateityp- und Größenfilter; ein Aho-Corasick-Durchlauf für alle Regeln |
| **Heuristik** | Punktesystem je Dateityp: **PE** (Packer, W+X-Abschnitte, Entropie, Einstiegspunkt, Imports wie Prozess-Injektion/Keylogger/Downloader, Overlay, Signatur-Präsenz), **ELF**, **PowerShell/Batch/VBS/JS/HTA/Shell/Python/PHP/ASP**, **Office-Makros** (VBA wird entpackt, MS-OVBA), **PDF**, **LNK**, Dateiname-Tarnung (doppelte Endung, RTLO, Programm als „.jpg“) |
| **Archive** | ZIP und OOXML (`.docx` …) rekursiv, mit Schutz vor Zip-Bomben (Tiefe, Einträge, Einzel-/Gesamtgröße) |
| **Scan-Arten** | Schnellscan (Prozesse, Autostart, Downloads/Desktop/Temp …), Vollscan, benutzerdefiniert (auch per Drag & Drop); parallel, mit **Pause** und **Abbrechen** |
| **Echtzeitschutz** | Dateiwächter im User-Mode (`notify`): scannt neue/geänderte Dateien, sobald sie fertig geschrieben sind; isoliert auf Wunsch eindeutig schädliche Funde automatisch (Verdächtiges wird nur gemeldet) |
| **Quarantäne** | XChaCha20-Poly1305, 1-MiB-Blöcke, manipulationssicher (Abschneiden/Verändern wird erkannt); Wiederherstellen überschreibt nie |
| **Selbstschutz** | Das eigene Programm und der Datenordner werden nie gemeldet/isoliert; Erkennungsmuster liegen im Binary nur verschleiert, sonst würde sich Sentinel selbst melden |
| **Robustheit** | Parser-Panics werden pro Datei abgefangen; defekte Regeln werden übersprungen (Warnung) statt den Start zu verhindern |
| **GUI** | Übersicht, Scan, Echtzeitschutz, Quarantäne, Protokoll, Einstellungen; **Whitelist** (Ordner, Dateien, Muster, Zulassen per Inhalt), Toasts, Bestätigungsdialoge |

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

Installer: `Sentinel-Setup.exe` (NSIS, Skript `installer/sentinel.nsi`) installiert nach `%ProgramFiles%\Sentinel`, legt Startmenü-Einträge und einen Deinstallations-Eintrag an; `/S` installiert still. Er liegt im Artefakt `sentinel-windows` und wird im CI-Lauf installiert und wieder deinstalliert.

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
sentinel-cli update [--check] [--url QUELLE] [--force] [--no-feeds | --feeds-only]
sentinel-cli update status | keys | trust <SCHLÜSSEL> [--label NAME] | untrust <ID> | rollback | reset
sentinel-cli feed list | add <NAME> <URL> | add --preset malwarebazaar | remove|enable|disable <ID> | key <ID> | fetch [ID]
sentinel-cli pack keygen --out DATEI | pubkey [DATEI] | build --input ORDNER --out ORDNER [--key DATEI] | verify ORDNER [--key SCHLÜSSEL]
sentinel-cli hash <DATEI>
```

Exit-Codes wie bei `clamscan`: `0` nichts gefunden, `1` Bedrohung gefunden, `2` Fehler. Bei `update --check` bedeutet `3`: Update verfügbar.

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

## Signatur-Updates und Feeds

<p align="center"><img src="docs/screenshots/updates.jpg" width="80%" alt="Einstellungen – Signatur-Updates (Demo-Paket)"></p>

Zwei getrennte Wege, die Erkennung aktuell zu halten:

| | **Signierte Updates** | **Externe Feeds** |
|---|---|---|
| Inhalt | Regeln, Hash-Listen, Freigaben | nur Hash-Listen (z. B. abuse.ch MalwareBazaar) |
| Echtheit | Ed25519-Signatur des Herausgebers | nur HTTPS – die Listen sind nicht signiert |
| Standard | **aus**, bis ein Schlüssel eingerichtet ist | **aus**, bis du einen Feed einträgst |
| Treffer heißen | wie in der Liste (`# name:`) | `Feed.<Name>` |
| Bedienung | *Einstellungen → Signatur-Updates* · `sentinel-cli update` | *Einstellungen → Externe Feeds* · `sentinel-cli feed` |

**Als Anwender:**

```bash
sentinel-cli update trust <ÖFFENTLICHER-SCHLÜSSEL> --label "Mein Feed"   # einmalig: dem Herausgeber vertrauen
sentinel-cli update                                                      # prüfen, laden, installieren
sentinel-cli update status                                               # Stand, Gültigkeit, letzter Versuch
sentinel-cli update rollback                                             # zurück zum vorherigen Paket
sentinel-cli feed add --preset malwarebazaar && sentinel-cli feed fetch  # externer Feed (ggf. API-Schlüssel: feed key)
```

Die Oberfläche prüft 20 Sekunden nach dem Start und danach im eingestellten Intervall (Standard 6 Stunden, nach Fehlern
spätestens nach 30 Minuten) – aber nur, wenn ein Schlüssel oder ein Feed eingerichtet ist. Die Quelle ist frei wählbar
(`https://…` oder ein Ordner, z. B. USB-Stick oder Netzlaufwerk). Hinter einem Firmen-Proxy mit eigener Zertifizierungsstelle
lässt sich über die Umgebungsvariable `SENTINEL_CA_BUNDLE=<PEM-Datei>` ein eigenes Wurzelzertifikat angeben; Proxy-Einstellungen
(`HTTPS_PROXY`) werden beachtet.

**Als Herausgeber** (Schlüssel erzeugen, Pakete bauen und signieren, täglicher GitHub-Workflow, der den Zweig `signatures`
veröffentlicht): siehe [`feed/README.md`](feed/README.md). Den geheimen Schlüssel erzeugst und verwaltest du selbst – er liegt weder
im Repository noch in diesem Programm; ohne eingetragenen öffentlichen Schlüssel installiert Sentinel nie ein Paket.

**Schutzmaßnahmen im Update-Pfad** (durch Tests abgedeckt, `crates/sentinel-engine/src/update/`):

* Erst die **Signatur**, dann wird das Manifest gelesen; jede Datei wird beim Schreiben gegen die signierte SHA-256-Summe
  geprüft, **bevor** sie entpackt wird (kein Entpacker auf unbeglaubigten Daten). Strenge Obergrenzen gegen Zip-/gzip-Bomben und
  überlange Dateien, nur sichere Dateinamen (kein `..`, keine Windows-Gerätenamen).
* **Keine Rückstufung** (Versionsnummer muss steigen), **Ablaufdatum** gegen eingefrorene Quellen, Mindestversion der Engine.
* Vor dem Austausch wird das komplette Paket **zur Probe geladen** (gültiges JSON, EICAR-Selbsttest – ein Paket kann die
  Testdatei nicht freigeben –, keine auffällige Schrumpfung). Der Austausch ist atomar und absturzsicher; das vorherige Paket bleibt
  für „Vorherige Version“. Eine zurückgesetzte Version wird nicht sofort wieder installiert.
* Mehrere Programme (GUI, CLI) können nicht gleichzeitig installieren (Sperrdatei). Reines `http://` ist nur für `localhost`
  erlaubt; Feed-Antworten ohne einen gültigen Hash (Fehler-/Anmeldeseiten) ersetzen nie die bisherige Liste; API-Schlüssel liegen
  in einer eigenen Datei (unter Linux/macOS nur für den Benutzer lesbar, Modus 600) und nie in der Konfiguration.

**Bewusst nicht dabei:** binäre Deltas (es werden ganze, geänderte Dateien geladen), Sperrlisten für Schlüssel, Updates des Programms
selbst und mehrere Kanäle gleichzeitig. Bei `raw.githubusercontent.com` kann ein neues Paket einige Minuten brauchen, bis es überall ankommt.

---

## Aufbau

```text
sentinel/
├─ crates/sentinel-engine/   Scan-Kern (keine UI-Abhängigkeit)
│   ├─ signatures.rs         Hash-/Muster-Datenbank, Aho-Corasick
│   ├─ heuristics/           pe · elf · script · office (MS-OVBA) · pdf/lnk · filename · strings
│   ├─ engine.rs · archive.rs   Pipeline je Datei, ZIP/OOXML
│   ├─ scanner.rs            Walker + Worker-Pool, Pause/Abbruch, Fortschritt
│   ├─ update/               crypto (Ed25519) · manifest · source (Ordner/HTTPS) · store · updater · feeds · pack · refresh
│   ├─ quarantine.rs · realtime.rs · journal.rs · targets.rs · config.rs
├─ crates/sentinel-cli/      Kommandozeile (inkl. update · feed · pack)
├─ crates/sentinel-gui/      egui-App: glass.rs (Primitive) · widgets.rs · background.rs · pages/ · updates.rs (Hintergrund-Updates)
└─ feed/                     Veröffentlichen: Anleitung und Regelordner für den Signatur-Feed (Workflow: .github/workflows/sentinel-feed.yml)
```

Pipeline je Datei: **Hash-Treffer** → (sonst) **Muster-Regeln** → **Heuristik** → **Archiv-Einträge** (rekursiv) →
Verdikt aus Punktwert und Empfindlichkeit (`Niedrig` 65/110, `Normal` 50/90, `Hoch` 35/70 für verdächtig/schädlich).
Einzelne Merkmale reichen nie allein für „schädlich“; erst Kombinationen überschreiten die Schwellen.

---

## Tests und Qualität

```bash
cargo test --workspace      # 135 Tests
cargo clippy --workspace --all-targets
```

* Die **Update-Kette** wird Ende-zu-Ende getestet: Paket bauen und signieren → aus Ordner **und** lokalem HTTP-Server installieren →
  Datenbank laden → Scan; dazu Angriffe (verändertes Manifest oder Datei, fremder Schlüssel, Rückstufung, abgelaufenes Paket, gzip-Bombe,
  Freigabe der Testdatei), Abbruch, Absturz-Wiederherstellung, Rollback und Zeitplan. Der CLI-Integrationstest
  (`crates/sentinel-cli/tests/update_flow.rs`) fährt dieselbe Kette mit dem echten Programm.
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
| Cross-Build `x86_64-pc-windows-gnu` (Release) | `sentinel-gui.exe` 15,1 MB (Subsystem *Windows GUI*, kein Konsolenfenster), `sentinel-cli.exe` 6,9 MB (*Console*; mit HTTPS/rustls für die Updates); ASLR, DEP und High-Entropy-ASLR aktiv; nur Systembibliotheken (`kernel32`, `user32`, `opengl32`, `gdi32`, `ws2_32`, …) |
| **Alle 128 Engine-Tests, die 6 GUI-Tests und der CLI-Integrationstest als Windows-Binaries unter Wine** | bestanden – inkl. Quarantäne, Dateiwächter (`ReadDirectoryChangesW`), Prozessliste, Windows-Pfade, Ausnahmen und die komplette Update-Kette (Ordner- und HTTP-Quelle, atomarer Ordnertausch, Rollback) |
| `sentinel-cli.exe` unter Wine | Testdatei → Scan → Fund → Quarantäne → Wiederherstellen; Schnellscan (Prozesse, Registry-Autostart, `%APPDATA%`, `%TEMP%`, …) und Vollscan über die Laufwerke |
| `sentinel-gui.exe` unter Wine | startet, rendert die Oberfläche per OpenGL, überwacht die Windows-Ordner, Scan → Fund → „Isolieren“ funktioniert |
| Fehlalarme auf **761 echten Windows-PE-Dateien** (637 MB, Wine-Systembibliotheken) | **0 Funde** auf „Normal“ und „Hoch“. Auf „Hoch“ fielen zuerst vier System-DLLs (`kernel32`, `kernelbase`, `wow64`, `msi`) knapp auf – API-Kombinationen zählen in DLLs seither nur noch etwa 40 % |
| Selbstscan der Windows-Programme (Stufe „Hoch“) | 0 Funde. Dabei fiel auf, dass der Demo-Modus Beispiel-Schadtexte im Klartext in die `.exe` legte und der EICAR-Text zusammenhängend im Binary stand – beides ist behoben (Demo nur per Feature, Texte verschleiert) |
| **GitHub Actions auf `windows-latest` (MSVC)** | **bestanden:** Tests, Release-Build und Selbsttest der echten `.exe` (`sentinel-cli.exe` erkennt die Testdatei, Exit-Code 1) sowie die komplette Update-Kette mit den Release-Programmen (Schlüssel erzeugen, Paket bauen/signieren/prüfen, Schlüssel vertrauen, installieren, Fund aus dem signierten Paket). Header-Prüfung: `sentinel-gui.exe` = *Windows GUI*, `sentinel-cli.exe` = *Console*, beide mit ASLR, DEP und High-Entropy-ASLR und **nur Windows-Systembibliotheken** – keine VC++-Laufzeit nötig (statische C-Laufzeit, siehe `.cargo/config.toml`). Tests laufen außerdem auf Ubuntu und macOS |

**Nicht geprüft:** die GUI auf einem *echten* Windows (sie wurde nur unter Wine gestartet; der CI-Runner hat keine Grafikkarte, deshalb
testet er nur die CLI), ein Rechner mit Defender/SmartScreen, DPI-/Mehrmonitor-Verhalten und das Verhalten unter Software-OpenGL.
Wine ist ein guter, aber kein vollständiger Ersatz für Windows.

---

## Grenzen

Was dieser Prototyp bewusst **nicht** kann (und der Plan für ein Produkt auf Malwarebytes-Niveau vorsieht):

* **Kein Kernel-Treiber.** Der Echtzeitschutz arbeitet im User-Mode und meldet Funde *nach* dem Schreiben; er kann den
  Start einer Datei nicht blockieren und schützt sich nicht gegen Beenden durch Schadsoftware (kein PPL/ELAM).
* **Kein Schutz der eigenen Konfiguration.** Einstellungen, Ausnahmen, die Liste vertrauenswürdiger Update-Schlüssel und installierte
  Pakete liegen im Benutzerordner; Schadsoftware mit Benutzerrechten kann sie ändern (etwa eine Ausnahme oder einen eigenen
  Schlüssel eintragen). Die Signaturprüfung schützt vor einer unsicheren **Quelle**, nicht vor einem Angreifer auf dem Rechner –
  dafür bräuchte es einen geschützten Dienst.
* **Keine Cloud-Reputation, kein Sandbox-/Telemetrie-Backend, kein ML-Modell.**
* **Kaum Signaturen.** Es werden nur Test-Regeln und generische Indikatoren mitgeliefert – keine Signaturen echter Familien.
  Update-Mechanismus und Feeds sind vorhanden, aber **eine laufend gepflegte Datenbank gibt es nur, wenn jemand sie als
  Herausgeber betreibt** (siehe `feed/README.md`) bzw. du öffentliche Hash-Listen als Feed einträgst.
* **Keine Entpacker/Emulation** (UPX & Co. werden erkannt, nicht entpackt), nur ZIP/OOXML-Archive (kein RAR/7z/TAR),
  kein Speicher-/Registry-/Rootkit-Scan, keine Authenticode-Prüfung (nur „Signatur vorhanden“), kein AMSI-Provider,
  kein Web-Schutz.
* **Fehlalarme sind möglich**, besonders bei Entwickler- und Admin-Werkzeugen (Skripte mit Download-Befehlen,
  Sicherheitstools, gepackte Programme). Über „Zulassen“, Ausnahmen und die Empfindlichkeit lässt sich das steuern.
* Dieses Repository enthält Erkennungsregeln im Klartext (Quelltext, Tests). Andere Virenscanner können einzelne
  Dateien daraus melden – das sind dann Fehlalarme auf Quelltext. Beim Scannen des Repositorys durch Sentinel selbst
  melden die Testquellen ebenfalls ihre Testmuster.

## Roadmap (aus dem Plan)

1. YARA-X-Regeln, binäre Delta-Updates, Schlüssel-Sperrlisten, Programm-Updates (Signatur-Feeds und signierte Updates sind umgesetzt)
2. Weitere Archivformate, Authenticode-Prüfung, Unpacker für gängige Packer
3. Verhaltensüberwachung (ETW/AMSI), Web-Schutz, Ransomware-Rollback
4. Windows-Minifilter-Treiber + Schutzdienst, macOS Endpoint Security
5. Zertifizierungen (AV-TEST/AV-Comparatives), Microsoft-Virus-Initiative

Siehe [`THIRD_PARTY.md`](THIRD_PARTY.md) für Schrift-, Icon- und Bibliothekslizenzen.
