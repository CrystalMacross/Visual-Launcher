# Signatur-Feed veröffentlichen

Sentinel kann signierte Signatur-Updates laden (`sentinel-cli update`, in der Oberfläche unter *Einstellungen → Signatur-Updates*).
Dieses Verzeichnis und der Workflow [`sentinel-feed.yml`](../../.github/workflows/sentinel-feed.yml) bauen und veröffentlichen
das Paket **als Herausgeber**. Wer Sentinel nur benutzt, braucht nichts davon.

```text
 Herausgeber (du)                               Anwender
 ────────────────                               ────────
 sentinel/feed/rules/*.json  ┐
 tägliche Hash-Liste         ├─ pack build ─▶ manifest.json  ─ signiert mit dem GEHEIMEN Schlüssel
 (MalwareBazaar, optional)   ┘                manifest.sig        │
                                              *.json / *.gz       ▼
                          Zweig „signatures“ (oder jeder HTTPS-Server / Ordner) ─▶ sentinel-cli update
                                                                    prüft mit dem ÖFFENTLICHEN Schlüssel
```

## Sicherheitsmodell in Kürze

* Jedes Paket enthält ein **Manifest** mit den SHA-256-Summen aller Dateien. Das Manifest ist mit **Ed25519** signiert;
  Sentinel liest es erst, nachdem die Signatur geprüft ist, und lädt jede Datei nur, wenn Größe und Summe passen.
  Eine unsichere Quelle (oder ein Man-in-the-Middle) kann deshalb nichts unterschieben.
* **Ohne eingerichteten Schlüssel gibt es keine Updates und keinen Netzwerkverkehr.** Der Anwender (oder der Build) muss dem
  öffentlichen Schlüssel eines Herausgebers erst vertrauen.
* **Keine Rückstufung:** Die Versionsnummer (`JJJJMMTTNN`) muss steigen. Ein altes, noch gültiges Paket wiederzugeben bringt nichts.
* **Ablaufdatum:** Pakete gelten 14 Tage für neue Installationen. Friert eine Quelle ein, meldet Sentinel „abgelaufen“ und
  bleibt beim installierten Stand.
* Vor dem Installieren wird das fertige Paket mit den eingebauten Regeln zur Probe geladen (gültiges JSON, EICAR-Selbsttest,
  keine auffällige Schrumpfung); erst dann werden die Ordner atomar getauscht. Das vorherige Paket bleibt für
  *Einstellungen → Vorherige Version* bzw. `sentinel-cli update rollback`.
* Der **geheime Schlüssel** verlässt den Herausgeber nie; Anwender kennen nur den öffentlichen.

## Einrichtung (einmalig)

1. **Schlüssel erzeugen** – auf deinem eigenen Rechner:

   ```bash
   sentinel-cli pack keygen --out signing.key
   ```

   Die Ausgabe zeigt den **öffentlichen Schlüssel** (44 Zeichen Base64) und seine Kurz-ID. Die Datei `signing.key` ist geheim:
   in einem Passwortmanager sichern, nie einchecken, nie weitergeben. (Sie wird nie überschrieben.)

2. **Geheimen Schlüssel als Secret hinterlegen** (Repository → Settings → Secrets and variables → Actions) mit dem Namen
   `SENTINEL_SIGNING_KEY` und dem Inhalt der Datei – oder per GitHub-CLI:

   ```bash
   gh secret set SENTINEL_SIGNING_KEY < signing.key
   ```

3. **Öffentlichen Schlüssel einbauen**, damit Sentinel-Programme dem Feed von Haus aus vertrauen: in
   `crates/sentinel-engine/data/trusted_keys.json` eintragen und das Programm neu bauen.

   ```json
   [ { "label": "Mein Sentinel-Feed", "key": "<öffentlicher Schlüssel, 44 Zeichen>" } ]
   ```

   Ohne neuen Build geht es pro Anwender: `sentinel-cli update trust <SCHLÜSSEL> --label "Mein Feed"` bzw. in der Oberfläche
   unter *Vertrauenswürdige Schlüssel*.

4. **Optional – MalwareBazaar:** Der Workflow lädt täglich die Liste der letzten Einreichungen von
   [abuse.ch MalwareBazaar](https://bazaar.abuse.ch/) (gemeinfreie Daten, CC0). Verlangt der Dienst einen API-Schlüssel,
   kostenlos bei abuse.ch erzeugen und als Secret `ABUSECH_AUTH_KEY` ablegen. Schlägt der Abruf fehl, werden nur Regeln und bereits
   vorhandene Tageslisten veröffentlicht (Warnung im Lauf).

5. **Workflow starten:** *Actions → Sentinel Signatur-Feed → Run workflow* (mit `dry_run`, um nur zu bauen und zu prüfen). Danach
   läuft er täglich um 03:17 UTC. Geplante Läufe starten **nur vom Standardzweig** aus – der Workflow muss also dort liegen.
   Die Quelle für Anwender ist dann

   ```text
   https://raw.githubusercontent.com/<Besitzer>/<Repository>/signatures
   ```

   (Standardwert in den Einstellungen; für ein privates Repository oder einen anderen Ort `--url` bzw. *Update-Quelle* ändern.)

## Eigene Regeln und Listen

* `sentinel/feed/rules/*.json` – kuratierte Regeldateien (Format: siehe [Eigene Signaturen](../README.md#eigene-signaturen)). Sie werden bei
  jedem Lauf in das Paket aufgenommen. Dateinamen: nur `A–Z a–z 0–9 . _ -`.
* `*.hashes` – Hash-Listen (ein SHA-256 je Zeile, optional `# name:`/`# category:`-Kopfzeilen). Der Workflow legt die täglichen
  MalwareBazaar-Listen im Zweig unter `chunks/` ab und behält die neuesten 14.
* Ein Paket lädt nur **geänderte** Dateien nach: Wer täglich aktualisiert, holt Manifest, Signatur (zusammen ~1 KB) und die
  neue Tagesliste.

## Ohne GitHub

```bash
sentinel-cli pack build --key signing.key --input regeln/ --out ausgabe/ --min-engine 0.1.0
sentinel-cli pack verify ausgabe/ --key <ÖFFENTLICHER-SCHLÜSSEL>
```

`ausgabe/` auf einen beliebigen HTTPS-Server, ein Netzlaufwerk oder einen USB-Stick legen; Anwender tragen den Ort als
*Update-Quelle* ein (`sentinel-cli update --url …`). Für Tests geht auch `http://localhost:…`.

## Betrieb und Fehlersuche

| Beobachtung | Ursache / Lösung |
|---|---|
| „Das Update ist abgelaufen“ | Der Workflow läuft nicht mehr (GitHub deaktiviert geplante Workflows in Repositories ohne Aktivität nach 60 Tagen) oder das Secret fehlt. Workflow manuell starten. |
| „…unbekannten Schlüssel signiert“ | Der Anwender kennt den öffentlichen Schlüssel nicht: `sentinel-cli update keys` vergleichen, `update trust` ausführen. |
| „Rückstufung abgelehnt“ | Die Quelle liefert eine ältere Version als installiert. Quelle prüfen; notfalls `sentinel-cli update reset`. |
| Neue Version wird ständig übersprungen | Der Anwender hat sie zurückgesetzt; mit `sentinel-cli update --force` trotzdem installieren, sonst gilt die nächste Version. |
| Nach Schlüsselverlust | Neuen Schlüssel erzeugen, in `trusted_keys.json` ergänzen, Programm ausliefern; den alten Schlüssel erst entfernen, wenn alle umgestellt sind (`update untrust`). Wer den alten Schlüssel noch vertraut, nimmt auch weiterhin Pakete damit an – bei einem **gestohlenen** Schlüssel also so schnell wie möglich ein Programm-Update mit neuem Schlüssel ausliefern. |

Stand der Anwender-Seite: `sentinel-cli update status`, Quelle prüfen: `sentinel-cli update --check`.
