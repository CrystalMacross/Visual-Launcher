# 3434 Launcher

Windows-Launcher für den **3434 Client** (Minecraft 1.21.11, Fabric) mit Microsoft-Login,
kompletter Modrinth-Bibliothek, Instanzen, Discord Rich Presence und DSGVO-Funktionen.

- Installer: `3434-Launcher-Setup-<version>.exe` (NSIS, mit Installationsassistent – **keine** Portable-Version)
- Daten: `%APPDATA%\3434 Launcher` (Konten verschlüsselt per Windows DPAPI, Instanzen, Spieldateien)

## Funktionen

- **3434 Client eingebaut**: eigene Instanz, die mitgelieferte Mod-Jar wird bei jedem Start aktualisiert, Fabric API kommt automatisch von Modrinth.
- **Microsoft-Login** (OAuth 2.0 mit PKCE → Xbox Live → XSTS → Minecraft), mehrere Konten, Skin-Köpfe direkt von Mojang.
- **Spielstart ohne Fremdbibliotheken**: Java-Laufzeit, Minecraft, Bibliotheken und Assets von Mojangs Servern (mit SHA-1-Prüfung), Fabric/Quilt über deren Meta-APIs.
- **Modrinth-Bibliothek**: Mods, Ressourcenpakete, Shader und Modpacks suchen, filtern (Version, Kategorien, Sortierung), Details mit Galerie und Versionsliste, Installation mit Abhängigkeiten. Shader installieren automatisch Iris + Sodium. Modpacks (`.mrpack`, Fabric/Quilt) werden als eigene Instanz angelegt.
- **Instanzen**: Vanilla, Fabric oder Quilt in jeder Version; Inhalte an-/ausschalten und entfernen, Live-Konsole, Spielzeit.
- **Discord Rich Presence** über die lokale Discord-IPC, nur mit Einwilligung (standardmäßig aus).
- **DSGVO**: Zustimmungsdialog beim ersten Start (nichts vorausgewählt), Rechtstexte im Launcher, Daten anzeigen (Art. 15), exportieren (Art. 20), löschen (Art. 17), Einwilligung widerrufen. Kein Tracking, keine eigenen Server.

## Vor dem ersten Release einrichten

Zwei IDs kann nur der Betreiber selbst anlegen. Sie gehören in `app.config.json`:

### 1. Microsoft-Login (`microsoftClientId`)

Die Client-ID kann entweder hier fest eingebaut oder direkt im Launcher unter *Einstellungen → Konten* eingetragen werden (ohne neuen Build; eine dort eingetragene ID hat Vorrang).

1. Im [Azure-Portal](https://portal.azure.com) → *App-Registrierungen* → *Neue Registrierung*.
2. Kontotyp: **Nur persönliche Microsoft-Konten**.
3. Umleitungs-URI: Plattform **Öffentlicher Client/nativ (mobil und Desktop)**, URI `https://login.microsoftonline.com/common/oauth2/nativeclient`.
4. Unter *Authentifizierung* „Öffentliche Clientflows zulassen“ auf **Ja**.
5. Die **Anwendungs-ID (Client-ID)** in `app.config.json` eintragen.
6. **Wichtig:** Neue Azure-Apps dürfen die Minecraft-API erst nach Freischaltung durch Mojang nutzen. Antrag über das offizielle Formular von Mojang/Microsoft („Minecraft API access“ für Launcher-Apps). Bis zur Freischaltung meldet der Launcher „Mojang hat die Anmeldung abgelehnt“.

### 2. Discord Rich Presence (`discordClientId`)

1. Im [Discord Developer Portal](https://discord.com/developers/applications) eine Anwendung „3434 Client“ anlegen.
2. Die **Application ID** in `app.config.json` eintragen.
3. Unter *Rich Presence → Art Assets* ein Bild mit dem Namen `logo` hochladen (z. B. `build/icon.png`).

### 3. Rechtstexte

In `resources/legal/*.md` die Platzhalter `[Vor- und Nachname / Firma]`, `[Straße und Hausnummer]`, `[PLZ und Ort, Land]` und `[Kontakt-E-Mail-Adresse]` ersetzen. Die Texte sind eine sorgfältige Vorlage, aber **keine Rechtsberatung** – vor einer öffentlichen Veröffentlichung von einer fachkundigen Person prüfen lassen. Bei inhaltlichen Änderungen `LEGAL_VERSION` in `src/main/store.ts` erhöhen, dann fragt der Launcher alle Nutzer erneut.

## Bauen

```bash
npm ci
npm run dist -- --win --publish never
```

Das Setup landet in `dist/`. Auf GitHub baut der Workflow `.github/workflows/blank.yml` das Setup auf einem Windows-Runner (manuell starten oder Tag `launcher-v*` pushen; Tags erzeugen ein GitHub-Release).

Neue 3434-Client-Version einbauen: `pvp-mod/release/3434-client-1.0.0.jar` nach `resources/3434-client.jar` kopieren und neu bauen.

## Tests

```bash
npm run build
node test/mock-modrinth.mjs 8765 &
xvfb-run node test/screenshots.cjs shots        # UI-Durchlauf mit Screenshots (Playwright)
```

`test/selftest.ts` installiert Java, Minecraft und Fabric in einen Wegwerf-Ordner und startet den 3434 Client bis zum Hauptmenü.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `src/main/auth.ts` | Microsoft → Xbox → Minecraft-Login, Token-Refresh, verschlüsselte Ablage |
| `src/main/game.ts` | Versionen, Fabric/Quilt-Profile, Bibliotheken, Assets, Start-Argumente, Log-Parser |
| `src/main/java.ts` | Java-Laufzeiten von Mojang |
| `src/main/modrinth.ts` | Suche, Installation mit Abhängigkeiten, Modpacks |
| `src/main/instances.ts` | Instanzen und deren Inhalte |
| `src/main/discord.ts` | Discord-IPC (Rich Presence) |
| `src/main/privacy.ts` | DSGVO: Auskunft, Export, Löschung |
| `src/renderer/` | Oberfläche (React) |
| `resources/legal/` | Nutzungsbedingungen, Terms of Service, Datenschutzerklärung |
