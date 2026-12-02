# 3434 Client – Minecraft 1.21.11 (Fabric)

Ein PvP-Client-Mod mit modernem Menü, verschiebbarem HUD und den typischen PvP- und Komfort-Features,
komplett neu geschrieben.

## Installation
1. **Fabric Loader** (0.17 oder neuer) für Minecraft **1.21.11** installieren.
2. **Fabric API** für 1.21.11 in `.minecraft/mods` legen.
3. `3434-client-1.0.0.jar` in `.minecraft/mods` legen.
4. Spiel starten – das Client-Hauptmenü erscheint.

## Tasten
| Taste | Funktion |
|---|---|
| **Rechts-Shift** | Client-Menü öffnen (Mods, Einstellungen) |
| **C** (halten) | Zoom, Mausrad ändert die Zoomstärke |
| **Linke Alt** (halten) | Freelook: umschauen, ohne dass sich die Figur dreht |

Alle Tasten lassen sich unter *Optionen → Steuerung → Tastenbelegung → 3434 Client* ändern.

### Bedienung
* **Client-Menü:** Links die Navigation (*Alle Mods*, *Aktiv*, Kategorien mit Zählern). Der Schalter auf einer Karte
  schaltet den Mod an/aus, ein Klick auf die Karte öffnet die Einstellungen (gruppiert in *Allgemein*, *Darstellung*, *Layout*).
  Einfach lostippen, `/` oder `Strg+F` startet die Suche. `Esc` geht schrittweise zurück (Popover → Einstellungen → Menü).
* **Tasten pro Modul:** In den Einstellungen jedes Moduls unter *Keybind* eine Taste festlegen (klicken, Taste drücken;
  `Esc` bricht ab, `Backspace` entfernt sie). Im Spiel schaltet die Taste das Modul an/aus.
* **Quick Swap:** Unter *Optionen → Steuerung → 3434 Client* die Tasten „Quick Swap A/B“ belegen; sie springen zum
  Hotbar-Slot mit dem im Modul gewählten Item (Crystal, Obsidian, Anchor, Glowstone, Pearl, Totem, Gapple, Sword, Axe).
* **Styles:** Modul *Styles* öffnen → *Open*. Resource-Pack-`.zip`s auf das Fenster ziehen (oder „Add .zip“ öffnet den
  Ordner `config/3434-client/styles`). Pro Item (Sword, Crystal, Obsidian, Anchor, Glowstone, Totem, Pearl, Gaps, Shield)
  einen Pack wählen und *Apply* drücken. Der Client baut daraus den Resource Pack „3434 Styles“ und lädt die Texturen neu,
  ohne Neustart.
* **Farben:** Klick auf eine Farbzeile öffnet den Farbwähler (Sättigung/Helligkeit, Farbton, Deckkraft, HEX-Eingabe,
  Chroma und Vorlagen).
* **HUD-Editor:** Elemente ziehen (rasten an Rändern, Mitte und anderen Elementen ein, `Shift` = frei), Mausrad skaliert,
  Rechtsklick öffnet die Einstellungen. Ein angeklicktes Element bekommt eine Werkzeugleiste (−/+, Einstellungen,
  Zurücksetzen) und lässt sich mit den Pfeiltasten pixelgenau verschieben (`Shift` = 10 px).

## Design
Die Oberfläche nutzt ein eigenes Design-System (`net.visualpvp.ui`): Farb-Tokens, die Schrift **Geist** in sieben Stufen,
**Lucide**-Icons sowie kantengeglättete Panels, Schatten und Verläufe als Nine-Slice-Sprites in 4-facher Auflösung.
Schrift und Icons werden pro GUI-Skalierung in nativer Auflösung gerastert und bleiben deshalb in jeder Größe scharf.
Fonts und Sprites erzeugt `tools/gen_ui_assets.py` (Lizenzen: Geist – SIL OFL 1.1, Lucide – ISC, siehe `src/main/resources/licenses`).

Einstellungen werden in `config/visual-pvp.json` gespeichert.

## Mods (53)
**HUD:** Armor Warning, Hotbar Numbers, Item Counter (Crystal/Anchor/Pearl/Totem/Gapple), Potion Bars, Pearl Cooldown, FPS, CPS, Ping, Keystrokes (mit CPS), Armor Status, Potion Effects, Coordinates (Richtung, Biom),
Direction HUD (Kompass), Reach Display, Combo Counter, Clock, Speed, Server Address, Memory, Totem Counter, Watermark

**PvP:** Toggle Sprint/Sneak, Custom Crosshair, Hit Color, No Hurt Cam, Low Fire, Hit Particles, Block Outline, Prediction (Crystal- und Anchor-Optimizer wie Allyly Opti: Client-side Removal/Placement, Instant Explosion, Instant Clicks, Resync), Hitboxes (eigene Farben, Farbwechsel in Reichweite), Quick Swap (Tasten für Hotbar-Items), Shield Tweaks (Schild verschieben/skalieren, tiefer beim Blocken, Status-Farben: bereit / blockt / von Axt deaktiviert – für dich und Gegner)

**Visual:** VFX (leuchtende Effekte am Item in der Hand: Waves, Ripples, Aura, Orbit, Helix, Flames, Sparkles, Rings, Lightning, Vortex – Farbe + zweite Verlaufsfarbe per Farbfeld), Trail (leuchtender Strahl an den Füßen der Gegner), Styles (Texturen pro Item aus eigenen Pack-.zips), Totem Tweaks (Pop-Größe, Pop-Transparenz, keine Equip-Animation), Night Vision, Hurt Vignette, Particle Trail, Zoom, Freelook, Motion Blur, Fullbright, Time Changer, Clear Weather, No Pumpkin Overlay, Custom Main Menu

**Utility:** Performance (mehr FPS / glattere Frametimes: schnelle Partikel-Physik, Partikel-Licht-Cache, verteilte Ambient-Partikel, Schilder-Text-Culling, weniger Audio-Updates, kein Frame-Yield, präziser FPS-Limiter, Windows-Timer-Auflösung, GC-Headroom), Client Theme (Akzentfarben, Blur, Animationen, Menü-Transparenz), Auto GG, Chat Timestamps, Auto Respawn, Auto Reconnect

Jedes HUD-Element hat Skalierung, Farben (auch Chroma/Regenbogen), Hintergrund und weitere Optionen.

## Selbst bauen
JDK 21 wird benötigt:
```
./gradlew build
```
Die Jar liegt danach in `build/libs/`. `./gradlew runClientGameTest` startet das echte Spiel headless,
testet Menüs, HUD, Zoom, Freelook und Kampf und speichert Screenshots unter `build/run/clientGameTest/screenshots`.
Auf GitHub baut der Workflow *Build 3434 Client* die Jar bei jedem Push automatisch (unter *Actions → Artifacts*).

Die Crystal-/Anchor-Prediction bildet das Verhalten von *Allyly Opti* 1.3.9 (MIT, Allyly) nach, siehe `src/main/resources/licenses/allyly-opti-MIT.txt`.
