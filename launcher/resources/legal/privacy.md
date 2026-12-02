# Datenschutzerklärung

**3434 Launcher und 3434 Client** · Version 1.0 · Stand: 2. Dezember 2026

Diese Datenschutzerklärung informiert dich nach Art. 13 der Datenschutz-Grundverordnung (DSGVO) darüber, welche personenbezogenen Daten bei der Nutzung der Software verarbeitet werden.

## 1. Kurzfassung

- Der Launcher hat **keine eigenen Server, keine Tracking- oder Analyse-Funktionen und keine Werbung**.
- Alle Daten bleiben **auf deinem Computer**. Zugangs-Tokens werden mit der Verschlüsselung deines Betriebssystems gespeichert.
- Der Launcher verbindet sich nur mit den Diensten, die für die gewünschte Funktion nötig sind (Microsoft, Mojang, Fabric/Quilt, Modrinth). Dabei sieht der jeweilige Dienst zwangsläufig deine IP-Adresse.
- **Discord Rich Presence ist standardmäßig aus** und wird nur mit deiner Einwilligung aktiviert.
- Du kannst deine Daten jederzeit unter *Einstellungen → Datenschutz* einsehen, exportieren und löschen.

## 2. Verantwortlicher

[Vor- und Nachname / Firma]  
[Straße und Hausnummer]  
[PLZ und Ort, Land]  
E-Mail: [Kontakt-E-Mail-Adresse]

Da wir selbst keine Daten auf eigenen Servern verarbeiten, betrifft unsere Verantwortung vor allem die Gestaltung der Software. Für die Verarbeitung bei den unten genannten Diensten sind deren Anbieter selbst verantwortlich.

## 3. Welche Daten verarbeitet werden

### 3.1 Lokal gespeicherte Daten

Im Datenordner des Launchers (Windows: `%APPDATA%\3434 Launcher`) werden gespeichert:

| Daten | Zweck | Rechtsgrundlage | Speicherdauer |
|---|---|---|---|
| Minecraft-Name, UUID, Skin-Adresse | Anzeige des Kontos, Spielstart | Art. 6 Abs. 1 lit. b DSGVO (Nutzung der Software) | bis du das Konto entfernst |
| Microsoft-Refresh-Token und Minecraft-Zugangstoken (verschlüsselt) | angemeldet bleiben, Spielstart | Art. 6 Abs. 1 lit. b DSGVO | bis du das Konto entfernst oder abmeldest |
| Einstellungen, Instanzen, Spielzeit, zuletzt gespielt | Funktion des Launchers | Art. 6 Abs. 1 lit. b DSGVO | bis du sie löschst |
| Zeitpunkt deiner Zustimmung zu den Rechtstexten | Nachweis der Zustimmung | Art. 6 Abs. 1 lit. c und f DSGVO | bis du sie widerrufst oder alle Daten löschst |
| Spieldateien, Mods, Welten, Logs | Spielen | Art. 6 Abs. 1 lit. b DSGVO | bis du sie löschst |

Diese Daten werden nicht an uns übermittelt.

### 3.2 Anmeldung mit Microsoft

Wenn du dich anmeldest, öffnet der Launcher die Anmeldeseite von Microsoft. Deine Zugangsdaten gibst du direkt bei Microsoft ein; der Launcher sieht sie nicht. Anschließend tauscht der Launcher die von Microsoft ausgestellten Tokens bei Xbox Live und den Minecraft-Diensten gegen einen Minecraft-Zugang und ruft dein Minecraft-Profil (Name, UUID, Skin) ab. Für das Anmeldefenster werden keine Cookies dauerhaft gespeichert.

Empfänger: Microsoft Corporation, One Microsoft Way, Redmond, WA 98052, USA, und Mojang AB, Schweden (Microsoft-Tochter). Rechtsgrundlage: Art. 6 Abs. 1 lit. b DSGVO. Datenschutzerklärung: https://privacy.microsoft.com/de-de/privacystatement

### 3.3 Downloads von Spieldateien

Beim Installieren und Starten lädt der Launcher Dateien von Mojang (Spiel, Java, Bibliotheken, Assets), FabricMC bzw. QuiltMC (Mod-Loader) und Modrinth (Fabric API). Dabei werden technisch notwendige Verbindungsdaten übertragen, insbesondere deine IP-Adresse, Datum und Uhrzeit sowie die Kennung „3434-Launcher/1.0.0“ (User-Agent). Rechtsgrundlage: Art. 6 Abs. 1 lit. b DSGVO.

### 3.4 Bibliothek (Modrinth)

Wenn du die Bibliothek öffnest, suchst oder Inhalte installierst, sendet der Launcher deine Suchbegriffe und Filter an Modrinth und lädt Bilder und Dateien von dessen CDN. Modrinth erhält dabei deine IP-Adresse und deine Suchanfragen. Anbieter: Rinth, Inc., USA. Rechtsgrundlage: Art. 6 Abs. 1 lit. b DSGVO. Datenschutzerklärung: https://modrinth.com/legal/privacy

### 3.5 Skins

Um dein Konto mit deinem Skin anzuzeigen, lädt der Launcher das Skin-Bild von textures.minecraft.net (Mojang/Microsoft). Es werden keine Dienste von Dritten für Avatare verwendet.

### 3.6 Discord Rich Presence (optional)

Nur wenn du zustimmst, zeigt der Launcher in deinem Discord-Profil an, dass du den Launcher nutzt bzw. welche Instanz und Minecraft-Version du spielst und seit wann. Der Launcher übergibt diese Angaben über eine lokale Schnittstelle an die auf deinem Computer laufende Discord-App; Discord überträgt sie an seine Server und zeigt sie anderen Nutzern an.

Anbieter: Discord Inc., 444 De Haro Street, San Francisco, CA 94107, USA. Rechtsgrundlage: deine Einwilligung, Art. 6 Abs. 1 lit. a DSGVO. Du kannst die Einwilligung jederzeit mit Wirkung für die Zukunft widerrufen, indem du *Einstellungen → Discord* ausschaltest. Datenschutzerklärung: https://discord.com/privacy

### 3.7 Der 3434 Client im Spiel

Der 3434 Client speichert seine Einstellungen lokal im Spielordner (`config/visual-pvp.json`, `config/3434-client/`). Er sendet keine Daten an uns oder Dritte. Die Kommunikation mit Minecraft-Servern erfolgt wie im normalen Spiel.

## 4. Übermittlung in Drittländer

Microsoft, Discord und Modrinth sitzen in den USA. Die Übermittlung erfolgt auf Grundlage des EU-US Data Privacy Framework (Angemessenheitsbeschluss der EU-Kommission vom 10. Juli 2023), soweit der jeweilige Anbieter zertifiziert ist, im Übrigen auf Grundlage von Standardvertragsklauseln der Anbieter bzw. weil sie für die von dir gewünschte Leistung erforderlich ist (Art. 49 Abs. 1 lit. b DSGVO).

## 5. Keine automatisierte Entscheidungsfindung

Es findet keine automatisierte Entscheidungsfindung oder Profilbildung nach Art. 22 DSGVO statt.

## 6. Deine Rechte

Du hast das Recht auf

- Auskunft (Art. 15 DSGVO) – *Einstellungen → Datenschutz → Meine Daten anzeigen*,
- Berichtigung (Art. 16 DSGVO),
- Löschung (Art. 17 DSGVO) – *Einstellungen → Datenschutz → Alle Daten löschen*,
- Einschränkung der Verarbeitung (Art. 18 DSGVO),
- Datenübertragbarkeit (Art. 20 DSGVO) – *Einstellungen → Datenschutz → Daten exportieren*,
- Widerspruch (Art. 21 DSGVO),
- Widerruf einer Einwilligung mit Wirkung für die Zukunft (Art. 7 Abs. 3 DSGVO),
- Beschwerde bei einer Datenschutz-Aufsichtsbehörde (Art. 77 DSGVO), z. B. der Behörde deines Wohnorts.

Da alle Daten lokal bei dir liegen, kannst du die meisten Rechte direkt im Launcher ausüben. Für Daten bei Microsoft, Mojang, Modrinth oder Discord wende dich bitte an den jeweiligen Anbieter.

## 7. Sicherheit

Tokens werden mit der Verschlüsselung des Betriebssystems (unter Windows DPAPI) gespeichert. Alle Verbindungen nutzen HTTPS. Heruntergeladene Dateien werden mit Prüfsummen auf Unverändertheit geprüft.

## 8. Kinder

Die Nutzung von Minecraft-Konten durch Kinder richtet sich nach den Regeln von Microsoft (Microsoft-Familie). Ist die Einwilligung in Discord Rich Presence nach Art. 8 DSGVO durch ein Kind unter 16 Jahren nicht wirksam, darf die Funktion nur mit Zustimmung der Eltern aktiviert werden.

## 9. Änderungen

Wir passen diese Datenschutzerklärung an, wenn sich die Software oder die Rechtslage ändert. Bei wesentlichen Änderungen fragt der Launcher beim nächsten Start erneut nach deiner Bestätigung.
