# CPVP Launcher

Ein schneller, datenschutzfreundlicher Minecraft-Launcher für Crystal PvP – geschrieben in **Rust**, mit einer
modernen Oberfläche (Glas-Design, animierte Aurora und schwebende Kristall-Splitter im Hintergrund) und zwei
eigenen Mods fest eingebaut: **CPVP Essentials** (PvP-Features) und **CPVP Boost** (mehr FPS).

![Startseite](docs/home.jpg)

## Was er kann

- **Anmeldung mit Microsoft** – im eigenen Browser (OAuth 2.0 mit PKCE). Der Launcher sieht dein Passwort nie.
- **Schneller Start** – ist alles einmal geladen, startet „Spielen“ Java in wenigen Millisekunden: kein
  Netzwerk, keine Prüfsummen, nur ein kurzer Blick, ob die Dateien noch da sind (gemessen: 5–9 ms vom Klick
  bis zum laufenden Java-Prozess). Mojangs Java-Laufzeit wird automatisch geladen und bekommt einmalig ihr
  Class-Data-Sharing-Archiv.
- **Instanzen** – beliebig viele, jede mit eigenen Mods, Paketen, Welten und Einstellungen (Arbeitsspeicher,
  Garbage Collector, Java-Argumente, Fenstergröße, direkt auf einen Server verbinden).
- **Eigene Instanzbilder** – Bild hochladen (PNG, JPG, WebP, GIF) oder eines der eingebauten Motive wählen.
  Hochgeladene Bilder werden neu kodiert, dabei fallen Metadaten wie GPS-Position weg.
- **Modrinth-Bibliothek** – Mods, Ressourcenpakete und Shader suchen, filtern und mit einem Klick installieren,
  inklusive benötigter Abhängigkeiten. Jede Datei wird per SHA-512 geprüft.
- **Dateien hochladen** – Mods und Texturepacks, die es nicht auf Modrinth gibt: per Knopf oder einfach ins
  Fenster ziehen. Der Launcher schaut in die Datei und erkennt, ob es eine Fabric-Mod, ein Ressourcenpaket oder
  ein Shader ist (Forge-Mods, Datenpakete und Modpacks werden mit einer verständlichen Meldung abgelehnt).
- **CPVP Essentials eingebaut** – jede Fabric-Instanz für 1.21.11 oder 26.4 bekommt die Mod automatisch, immer in der
  Version, die zum Launcher gehört (plus Fabric API von Modrinth). Alle Module (Damage Tint, Low Shield, Totem Tweaks, …)
  lassen sich direkt im Launcher einstellen, im Tab **CPVP Essentials** der Instanz – Änderungen übernimmt die
  Mod innerhalb einer Sekunde, auch während das Spiel läuft. Für Minecraft 26.4 lädt der Launcher automatisch
  Java 25 (Mojangs Laufzeit) und setzt die 26.4-Versionen der eingebauten Mods ein.
- **FPS-Boost** – die eigene Performance-Mod [CPVP Boost](../cpvp-boost) ist ebenfalls eingebaut: Sie zeichnet
  keine Entities und Partikel, die komplett hinter Blöcken stecken, und schickt die Chunks mit weniger
  OpenGL-Aufrufen an die Grafikkarte (die Schalter dafür stehen in den Einstellungen der Instanz und gelten
  sofort). Dazu ein Knopf „Grafik für maximale FPS“ (kein VSync, kein FPS-Limit, keine Wolken, weniger Partikel,
  Sichtweite höchstens 12 Chunks) und unter Windows: Java auf der leistungsstarken Grafikkarte (Laptops mit zwei
  GPUs) und eine höhere Priorität für das Spiel.
- **Echte Logos** – Mods und Pakete zeigen ihr Modrinth-Logo, auch hochgeladene Dateien (sie werden einmal
  anhand ihrer Prüfsumme auf Modrinth nachgeschlagen).
- **Konsole** mit der Ausgabe des Spiels und Absturzerkennung.
- Deutsch und Englisch.

| Instanz | Bibliothek |
|---|---|
| ![Instanz](docs/instance.jpg) | ![Bibliothek](docs/library.jpg) |

## Datenschutz (DSGVO)

![Datenschutz](docs/privacy.jpg)

- **Keine Telemetrie, keine Werbung, keine Analyse.** Die Oberfläche lädt keine Schriften, Skripte oder Bilder
  von fremden Servern (strenge Content-Security-Policy); Bilder aus der Bibliothek holt der Rust-Teil und reicht
  sie als Daten durch.
- **Tokens nur im Schlüsselbund des Systems** (Windows-Anmeldeinformationsverwaltung, macOS-Schlüsselbund,
  Secret Service unter Linux) – nie in Dateien. Ohne Schlüsselbund bleiben sie nur im Arbeitsspeicher.
- **Das Zugangstoken steht nie auf der Befehlszeile**, wo jedes Programm auf dem Rechner es lesen könnte: Es
  geht über eine Java-Argumentdatei, die nur der Benutzer lesen kann und die gelöscht wird, sobald Java sie
  gelesen hat. `--clientId` und `--xuid` (nur für Mojangs Telemetrie) werden gar nicht übergeben.
- **Tokens werden in Logs geschwärzt** – im Launcher-Log und in der Spielausgabe.
- **Spielerköpfe** werden lokal aus dem Skin ausgeschnitten statt über Drittdienste geladen.
- **Rechte nach DSGVO direkt in der App:** Datenexport als ZIP (Art. 15/20), „Persönliche Daten löschen“ und
  „Alles löschen“ (Art. 17), einstellbare Aufbewahrung der Logs (Art. 5) und beim ersten Start ein kurzer
  Datenschutzhinweis (Art. 13).
- Die Seite **Datenschutz** im Launcher listet jeden Server, mit dem er spricht, und wozu:
  Microsoft/Xbox (Anmeldung), Mojang (Spiel, Bibliotheken, Sounds, Java, Profil), Fabric und Modrinth.

## Download

Jeder Push baut den Launcher für Windows und Linux (GitHub Actions, Workflow **CPVP Launcher**), Releases und
manuelle Läufe („Run workflow“) zusätzlich für macOS. Die Dateien liegen beim jeweiligen Lauf unter *Artifacts*:

- **Windows:** `cpvp-launcher-Windows` → `CPVP Launcher_…_x64-setup.exe` (Installer, kein Admin nötig),
  `.msi` oder `CPVP-Launcher-portable.exe`
- **Linux:** `cpvp-launcher-Linux` → `.AppImage` oder `.deb`
- **macOS:** `cpvp-launcher-macOS` → `.dmg` (nur Releases und manuelle Läufe: GitHubs Mac-Runner sind oft
  stundenlang nicht verfügbar)

Ein Tag `cpvp-launcher-v1.0.0` erstellt daraus ein GitHub-Release (`launcher-v…` gehört dem Visual Launcher). Die
Builds sind nicht signiert: Windows SmartScreen („Weitere Informationen → Trotzdem ausführen“) bzw. macOS
Gatekeeper (Rechtsklick → Öffnen) fragen deshalb beim ersten Start nach.

## Microsoft-Anmeldung

Der Launcher hat eine eigene Azure-App, ihre ID ist fest eingebaut (`core/build.rs`) – Spieler müssen nichts
einrichten:

| | |
|---|---|
| App-Name | `CPVP Launcher` |
| Anwendungs-ID (Client) | `2f228208-2bba-4b99-8409-e2cbeeb3ef1c` |
| Verzeichnis-ID (Mandant) | `1107c253-3719-48ae-b99b-9ab98e1bc7cb` |
| Kontotypen | nur persönliche Microsoft-Konten |
| Umleitungs-URI | Öffentlicher Client/nativ (mobil und Desktop): `http://localhost` |
| Öffentliche Clientflows | aktiviert |

Die Client-ID ist kein Geheimnis (öffentlicher Client, PKCE); ein Client-Secret wird nicht benutzt.

**Freischaltung durch Mojang:** Neue Azure-Apps dürfen die Minecraft-Dienste erst benutzen, wenn Mojang sie
freigegeben hat (Antrag: <https://aka.ms/mce-reviewappid>, wird wöchentlich bearbeitet). Bis dahin klappt die
Microsoft- und Xbox-Anmeldung, aber Minecraft antwortet mit 403 und der Launcher meldet „Mojang hat die Anmeldung
über den CPVP Launcher noch nicht freigeschaltet“. Die Freigabe gilt für die App-ID: Sobald sie da ist, funktioniert
die Anmeldung in allen schon verteilten Builds, ohne Update. Fremde IDs (etwa die des offiziellen Launchers) zu
benutzen ist nicht erlaubt.

**Eigene Builds mit eigener App** (Forks): eine App wie oben registrieren, freischalten lassen und die ID entweder
als Repository-Variable `CPVP_MSA_CLIENT_ID` (*Settings → Secrets and variables → Actions → Variables*) oder beim
Bauen als Umgebungsvariable setzen. Einzelne Spieler können sie auch im Launcher unter *Einstellungen →
Microsoft-Anmeldung* eintragen.

## Selbst bauen

Benötigt Rust (stable) und – für das Installationspaket – Node.js. Unter Linux zusätzlich:
`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev libdbus-1-dev`.

```bash
cd cpvp-essentials && ./gradlew build && cd ..   # die eingebauten Mods (1.21.11, Java 21)
cd cpvp-boost && ./gradlew build && cd ..
(cd cpvp-essentials/versions/26.4 && ./gradlew build)   # und für 26.4 (Java 25)
(cd cpvp-boost/versions/26.4 && ./gradlew build)
cd cpvp-launcher
cargo build --release -p cpvp-launcher           # nur die Programmdatei
npx @tauri-apps/cli@^2 build                     # Installer (NSIS/MSI, AppImage/deb, dmg)
```

Ohne gebaute Mods entsteht ein Launcher ohne die eingebauten Mods. Mit `CPVP_ESSENTIALS_JAR=<pfad>` und
`CPVP_BOOST_JAR=<pfad>` (für 26.4: `CPVP_ESSENTIALS_JAR_26_4`, `CPVP_BOOST_JAR_26_4`) lassen sich bestimmte Jars einbauen, mit `CPVP_MSA_CLIENT_ID=<id>` eine andere Azure-App-ID.

## Tests

```bash
cargo test -p cpvp-core                 # Regeln, Downloads, Argumente, Upload-Erkennung, Login-Ablauf, DSGVO …
cargo test -p cpvp-core -- --ignored    # zusätzlich gegen die echte Modrinth-API
```

Der echte Start: `examples/smoke.rs` installiert Minecraft 1.21.11 mit Fabric, Fabric API, CPVP Essentials und
CPVP Boost in einen Testordner und startet das Spiel mit einer Test-Identität (ohne Microsoft-Konto, also ohne
Mehrspieler). Er schlägt fehl, wenn das Token in der Ausgabe auftaucht, die Argumentdatei liegen bleibt, eine der
eingebauten Mods nicht lädt oder das Spiel nicht hochkommt:

```bash
CPVP_LAUNCHER_HOME=/tmp/cpvp-smoke cargo run --release --example smoke -- --strict
```

Die CI führt das bei jedem Push unter Linux (bis zum Titelbildschirm) und Windows (Java + Fabric) aus – jeweils
zweimal, der zweite Start muss den schnellen Weg nehmen.

## Aufbau

```
cpvp-launcher/
├── core/        cpvp-core: Downloads, Mojang/Fabric/Java, Start, Login, Konten, Instanzen,
│                Upload-Erkennung, Modrinth, Instanzbilder, DSGVO – ohne Fenster, gut testbar
├── src-tauri/   die App: Tauri-Befehle zwischen Oberfläche und Kern
└── ui/          Oberfläche: HTML/CSS/JavaScript ohne externe Abhängigkeiten
    └── js/bg.js     Hintergrund: Aurora (WebGL-Shader) und Kristall-Partikel
```

Daten liegen unter `%APPDATA%\CPVP Launcher` (Windows), `~/Library/Application Support/CPVP Launcher` (macOS)
bzw. `~/.local/share/cpvp-launcher` (Linux) – ein Ordner, also restlos löschbar.

## Lizenz

MIT – siehe [LICENSE](LICENSE). Minecraft ist eine Marke von Mojang Studios; dieser Launcher ist kein
offizielles Minecraft-Produkt und nicht von Mojang oder Microsoft genehmigt oder mit ihnen verbunden.

Die Pixel-Schrift der Überschriften ist [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) unter der SIL Open
Font License 1.1 (`ui/fonts/PixelifySans-OFL.txt`). Sie liegt im Launcher selbst und wird nicht aus dem Netz geladen.
