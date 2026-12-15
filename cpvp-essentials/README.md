# CPVP Essentials

Fabric-Mod für **Minecraft 1.21.11 und 26.4** mit allem, was man im Crystal PvP braucht – in einem modernen Glas-Menü
mit einem echten, schwebenden End-Kristall als Logo oben links und animiertem Hintergrund (wandernde
Aurora-Lichter, Lichtstrahlen, aufsteigende Kristallsplitter und Lichtpunkte, die um das Fenster laufen).

Im [CPVP Launcher](../cpvp-launcher) ist die Mod bereits eingebaut.

![CPVP Essentials Menü](docs/menu.png)

## Features

| Modul | Was es macht | Einstellungen |
|---|---|---|
| **Crystal Optimizer** | Ein geschlagener End-Kristall verschwindet sofort statt erst, wenn der Server antwortet. Das Fadenkreuz zeigt direkt auf den Obsidian dahinter, der nächste Kristall geht im selben Tick raus – Crystal PvP fühlt sich an wie 0 Ping. | Schutz vor Geister-Kristallen |
| **Anchor Optimizer** | Ein geladener Seelenanker verschwindet beim Zünden sofort, der nächste Anker lässt sich direkt setzen – Anchoren fühlt sich an wie 0 Ping. | – |
| **No Explosion Sounds** | Schaltet den Explosionssound von End-Kristallen, Seelenankern und TNT stumm. Alle anderen Sounds bleiben. | Lautstärke 0–100 % (0 = stumm, sonst leise) |
| **Low Fire** | Schiebt das Feuer auf dem Bildschirm nach unten und macht es durchsichtig. | Absenkung 0–100 %, Deckkraft 10–100 % |
| **Low Shield** | Hält dein Schild in der Ego-Perspektive tiefer, damit es nicht die Bildschirmmitte verdeckt – du siehst dein Ziel auch beim Blocken. | Absenkung 0–100 % |
| **No Explosion Particles** | Entfernt die Explosionswolken (Kristalle, Anker, TNT). Windkugeln und andere Partikel bleiben. | Rauch & Trümmer zusätzlich ausblenden |
| **No Fire** | Blendet das Feuer auf deinem Bildschirm komplett aus. | Optional auch Flammen auf Spielern & Mobs ausblenden |
| **Motion Blur** | Bewegungsunschärfe für die 3D-Welt, unabhängig von der Bildrate. HUD und Menüs bleiben scharf. | Stärke 5–100 % |
| **Damage Tint** | Färbt das rote Aufblitzen getroffener Spieler und Mobs in deiner Wunschfarbe. Keine rote Vignette am Bildschirmrand. | 8 Trefferfarben, Stärke 0–100 % |
| **Totem Tweaks** | Kleinere oder keine Pop-Animation, weniger Partikel, Pop-Sound aus und ein Pop-Zähler im Chat („Steve hat 3 Totems gepoppt“, „… ist nach 3 Totems gestorben“). | Animationsgröße, Partikelmenge, Sound, Zähler, Zähler zurücksetzen |

Alles ist rein clientseitig – auf dem Server muss nichts installiert werden.

### So arbeiten die Optimizer

Ohne Optimizer bleibt ein geschlagener Kristall so lange stehen, bis die Antwort des Servers da ist – bei 100 ms
Ping also 100 ms, in denen ein Rechtsklick noch den alten Kristall trifft statt den nächsten zu setzen. Die
Optimizer nehmen Kristall bzw. Anker sofort weg und richten das Fadenkreuz neu aus.

- Es wird **nichts zusätzlich an den Server geschickt** – die Mod ändert nur, was dein Client anzeigt.
  Die Regeln des jeweiligen Servers gelten trotzdem.
- Ein Kristall wird nur weggenommen, wenn der Schlag ihn auch auf dem Server zerstört: Schaden der Waffe,
  Stärke, Schwäche und Schärfe werden dafür genauso verrechnet wie auf dem Server. Mit Schwäche und leerer
  Hand bleibt der Kristall also stehen.
- **Schutz vor Geister-Kristallen:** Bestätigt der Server den Treffer nicht rechtzeitig (z. B. ein
  unzerstörbarer Kristall), taucht der Kristall nach etwa einer Sekunde plus dem doppelten Ping wieder auf.
- Der Anker wird innerhalb der normalen Block-Vorhersage von Minecraft entfernt: Lehnt der Server den Klick
  ab (zu weit weg, Spawnschutz, …), setzt seine Antwort den Anker von selbst wieder hin. Im Nether wird nichts
  vorhergesagt, weil Anker dort nicht explodieren, sondern den Spawnpunkt setzen.

## Installation

1. [Fabric Loader](https://fabricmc.net/use/) (0.16.10 oder neuer) für Minecraft 1.21.11 installieren.
2. [Fabric API](https://modrinth.com/mod/fabric-api) für 1.21.11 in den `mods`-Ordner legen.
3. `cpvp-essentials-1.2.0.jar` in den `mods`-Ordner legen.
4. Optional: [Mod Menu](https://modrinth.com/mod/modmenu) – dann gibt es das Menü auch über die Mod-Liste.

## Bedienung

- **Rechte Umschalttaste** (änderbar unter *Optionen → Steuerung → CPVP Essentials*) oder **`/cpvp`** öffnet das Menü.
- Links ein Modul auswählen (oder mit dem Mausrad über der Liste wechseln), oben rechts an- und ausschalten,
  darunter die Feineinstellungen.
- Tastatur: **↑ / ↓** wechselt das Modul, **Enter** schaltet es an/aus, die Menütaste schließt das Menü wieder.
- **Modul zurücksetzen** stellt die Standardwerte des gewählten Moduls wieder her.
- Die Einstellungen werden automatisch in `config/cpvp-essentials.json` gespeichert.
- Das Menü ist auf Deutsch und Englisch (folgt der Spielsprache).

## Selbst bauen

Benötigt Java 21.

```bash
./gradlew build
```

Die fertige Mod liegt danach unter `build/libs/cpvp-essentials-1.2.0.jar`.

## Automatischer Test im Spiel

Die Mod hat einen Fabric-Client-Gametest (`src/gametest`), der ein echtes Minecraft startet, das Menü bedient
(Tastatur, Maus, Schalter, Slider) und in einer Testwelt End-Kristalle sprengt, den Spieler anzündet, Schaden
macht und Totems poppen lässt. Dabei wird geprüft, dass die Explosionspartikel und -sounds wirklich weg sind,
der Bildschirmrand bei Treffern nicht rot wird, der Pop-Zähler stimmt usw. Für die Optimizer klickt der Test wie ein schneller Spieler: Kristall schlagen und
den nächsten setzen im selben Tick (mit und ohne Optimizer), Schwäche mit leerer Hand und mit Schwert, ein
unzerstörbarer Kristall für den Geister-Schutz, Anker zünden und neu setzen im selben Tick und ein Anker, den
der Server ablehnt. Screenshots landen in `build/run/clientGameTest/screenshots`.

```bash
./gradlew runClientGameTest
```

Auf einem Linux-Server ohne Bildschirm:

```bash
xvfb-run -a -s "-screen 0 1920x1080x24" ./gradlew runClientGameTest
```

Der GitHub-Actions-Workflow `.github/workflows/cpvp-essentials.yml` baut die Mod bei jedem Push, führt den
Test im Spiel aus und lädt Jar und Screenshots als Artefakte hoch. Ein Tag `cpvp-v1.2.0` erstellt ein Release.

## Änderungen

- **1.2.0** – Neues Menü-Design mit animiertem Hintergrund; das Fenster passt sich jeder Seite an, sodass alle
  Optionen ohne Scrollen und ohne leere Flächen hineinpassen. Einstellungen, die der CPVP Launcher ändert,
  werden auch während des Spiels sofort übernommen. Die rote Vignette am Bildschirmrand (Damage Tint)
  ist entfernt; Damage Tint ändert nur noch die Trefferfarbe von Spielern und Mobs.
- **1.1.0** – Crystal Optimizer und Anchor Optimizer.
- **1.0.0** – Erste Version.

## Lizenz

MIT – siehe [LICENSE](LICENSE).

## Minecraft 26.4

Die Version für 26.4 liegt in `versions/26.4` und benutzt dieselben Quelldateien. Nur wo 26.4 etwas geändert hat
(neue Render-Engine, SDL3 statt GLFW, umbenannte Klassen), ersetzt eine Datei in `versions/26.4/src` die
gemeinsame. Gebaut wird mit Java 25:

```bash
cd versions/26.4 && ./gradlew build                 # build/libs/cpvp-essentials-<version>+26.4.jar
SDL_VIDEO_FORCE_EGL=1 xvfb-run -a ./gradlew runClientGameTest   # dieselben In-Game-Tests auf 26.4
```

Unterschied zu 1.21.11: Im Hauptmenü (ohne geladene Welt) zeigt das Menü keine Item-Symbole, weil 26.4 Items
erst mit einer Welt vollständig lädt.
