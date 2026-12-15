# Kuratierte Regeln für den Signatur-Feed

Hier abgelegte `*.json`-Dateien (Regelformat: siehe [`../../README.md`](../../README.md#eigene-signaturen)) nimmt der Workflow
[`sentinel-feed.yml`](../../../.github/workflows/sentinel-feed.yml) bei jedem Lauf in das signierte Update-Paket auf.

Das Verzeichnis ist absichtlich leer: Sentinel liefert keine Signaturen echter Schadsoftware mit. Neue Regeln vorher prüfen:

```bash
sentinel-cli pack build --key <Schlüsseldatei> --input sentinel/feed/rules --out /tmp/paket   # lehnt fehlerhafte Regeln ab
sentinel-cli scan <bekannt-saubere-Dateien> --level high                                     # Fehlalarme suchen
```

Nur Buchstaben, Ziffern, `.`, `_` und `-` in Dateinamen. Ohne Klartext-Muster in Textdateien arbeiten, wenn möglich:
`pattern_b64` (Base64) verhindert, dass andere Scanner die Regeldatei selbst melden.
