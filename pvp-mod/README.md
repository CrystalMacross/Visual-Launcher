# Visual PvP – Minecraft 1.21.11 (Fabric)

Ein PvP-Client-Mod mit modernem Menü, verschiebbarem HUD und den typischen PvP- und Komfort-Features,
komplett neu geschrieben.

## Installation
1. **Fabric Loader** (0.17 oder neuer) für Minecraft **1.21.11** installieren.
2. **Fabric API** für 1.21.11 in `.minecraft/mods` legen.
3. `visual-pvp-1.0.0.jar` in `.minecraft/mods` legen.
4. Spiel starten – das Client-Hauptmenü erscheint.

## Tasten
| Taste | Funktion |
|---|---|
| **Rechts-Shift** | Client-Menü öffnen (Mods, Einstellungen) |
| **C** (halten) | Zoom, Mausrad ändert die Zoomstärke |
| **Linke Alt** (halten) | Freelook: umschauen, ohne dass sich die Figur dreht |

Alle Tasten lassen sich unter *Optionen → Steuerung → Tastenbelegung → Visual PvP* ändern.

Im Menü: **Linksklick** auf eine Karte schaltet den Mod an/aus, **Rechtsklick** oder ⚙ öffnet die Einstellungen.
Einfach lostippen startet die Suche. **Edit HUD Layout** öffnet den Editor: Elemente ziehen,
mit dem Mausrad skalieren, Rechtsklick für Einstellungen, Shift halten = ohne Einrasten verschieben.

Einstellungen werden in `config/visual-pvp.json` gespeichert.

## Mods (32)
**HUD:** FPS, CPS, Ping, Keystrokes (mit CPS), Armor Status, Potion Effects, Coordinates (Richtung, Biom),
Direction HUD (Kompass), Reach Display, Combo Counter, Clock, Speed, Server Address, Memory, Totem Counter, Watermark

**PvP:** Toggle Sprint/Sneak, Custom Crosshair, Hit Color, No Hurt Cam, Low Fire, Hit Particles, Block Outline

**Visual:** Zoom, Freelook, Fullbright, Time Changer, Clear Weather, No Pumpkin Overlay, Custom Main Menu

**Utility:** Client Theme (Akzentfarben, Blur, Animationen), Auto GG

Jedes HUD-Element hat Skalierung, Farben (auch Chroma/Regenbogen), Hintergrund und weitere Optionen.

## Selbst bauen
JDK 21 wird benötigt:
```
./gradlew build
```
Die Jar liegt danach in `build/libs/`. `./gradlew runClientGameTest` startet das echte Spiel headless,
testet Menüs, HUD, Zoom, Freelook und Kampf und speichert Screenshots unter `build/run/clientGameTest/screenshots`.
Auf GitHub baut der Workflow *Build Visual PvP mod* die Jar bei jedem Push automatisch (unter *Actions → Artifacts*).
