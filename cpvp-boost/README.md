# CPVP Boost

Eigene Performance-Mod für **Minecraft 1.21.11 und 26.4** (Fabric) aus dem [CPVP Launcher](../cpvp-launcher). Rein
clientseitig, braucht nur den Fabric Loader (keine Fabric API). Im CPVP Launcher ist sie eingebaut und pro Instanz
abschaltbar.

<img src="src/main/resources/assets/cpvpboost/icon.png" width="96" alt="CPVP Boost">

## Was sie macht

| Optimierung | Was passiert | Schalter |
|---|---|---|
| **Entity-Culling** | Minecraft berechnet jedes Bild, welche 16×16×16-Abschnitte („Sections“) von der Kamera aus überhaupt erreichbar sind – über offene Flächen, durch Luft, Glas usw. (der *Section Occlusion Graph*). Vanilla nutzt das nur für Blöcke. CPVP Boost nutzt es auch für Entities: Was komplett hinter Blöcken steckt (Mob-Farm hinter der Wand, Rüstungsständer im Keller, Kristalle hinter Obsidian), wird nicht mehr gezeichnet. | `entityCulling` |
| **Partikel-Culling** | Dasselbe für Partikel, z. B. Explosionen hinter einer Wand. | `particleCulling` |
| **Schnelles Chunk-Rendering** | Vanilla schickt jede Section einzeln an die Grafikkarte (oft einige tausend Draws pro Bild) und bindet dabei für jeden Draw das Vertex-Array und den Index-Buffer neu, sucht die Uniform in einer Hash-Map und legt ein neues Lambda an; außerdem kopiert es pro Section die Kameramatrix und liest die Uhr. CPVP Boost macht dieselbe OpenGL-Arbeit ohne das Überflüssige: weniger Treiberaufrufe und weniger Speicher-Müll (seltener Garbage Collection, gleichmäßigere Frametimes). | `fastChunkRendering` |

Nie ausgeblendet werden: **Spieler**, leuchtende Entities (Glowing), Entities mit Namensschild, angeleinte Tiere,
Strahlen (Endkristall-Strahl, Wächter), Angelschnüre, Blitze, Display-Entities (Hologramme) und sehr große
Entities. Eine Entity wird nur übersprungen, wenn **jede** Section, die ihre (um einen Block vergrößerte)
Hitbox berührt, von der Kamera aus unerreichbar ist – also genau dann, wenn auch Vanilla die Blöcke dort nicht
zeichnet.

## Gemessen

Die In-Game-Tests (`./gradlew runClientGameTest`) bauen eine geschlossene Steinbox mit Entities darin und eine
mit Entities davor, und prüfen bei jedem Lauf:

- alle Entities in der geschlossenen Box werden ausgeblendet, die davor nicht – gezeichnete Entities pro Bild:
  **86 (Vanilla) → 5 (CPVP Boost)**,
- ein Fenster in der Box: alles, was man hindurch sehen kann, wird sofort wieder gezeichnet,
- **Screenshots mit CPVP Boost an und aus sind pixelgleich** (0 abweichende Pixel) – es verschwindet nichts
  Sichtbares,
- Partikel in der Box werden ausgeblendet (über 500 pro Bild im Test),
- in einer „Mob-Farm“ mit 486 Entities hinter der Wand wird jede einzelne ausgeblendet,
- der schnelle Chunk-Pfad läuft wirklich und spart doppelte Binds.

Danach misst ein Benchmark die Zeit pro Bild mit allen Optimierungen an und aus (abwechselnd, Median aus
6 Runden). Die CI läuft ohne Grafikkarte (Software-Rendering), die Zahlen dort sind deshalb nur ein Vergleich
an/aus, keine echten FPS – siehe Zusammenfassung des Workflows **CPVP Boost**.

Ein Lauf (Software-Rendering mit Mesa llvmpipe, 320×180 Pixel, damit die CPU-Arbeit zählt und nicht das
Pixel-Füllen der Software-„Grafikkarte“):

| Szene | Vanilla | CPVP Boost |
|---|---|---|
| „Mob-Farm“: 486 Entities hinter einer Wand, Kamera davor | 36 FPS (28,0 ms), 415 Entities gezeichnet | **90 FPS (11,1 ms), 5 Entities gezeichnet – +153 %** |
| Offenes Gelände ohne Entities | 100 FPS (9,96 ms) | 102 FPS (9,85 ms) – +1 %, im Rahmen der Messgenauigkeit |
| OpenGL-Aufrufe für die Chunks (106 Draws pro Bild) | ca. 530 pro Bild | ca. 320 pro Bild (−39 %) |

Mit einer echten Grafikkarte sind die absoluten FPS viel höher; wie viel CPVP Boost bringt, hängt davon ab, wie
viel Verdecktes in der Szene ist.

Ehrlich gesagt: Eine Verdopplung der FPS wie mit Sodium gibt es nur mit einem komplett neuen Chunk-Renderer
(alle Sections einer Region in einem Buffer, Multi-Draw). CPVP Boost ändert nichts an dem, was du siehst, und
holt die Zeit dort heraus, wo Vanilla Arbeit für Unsichtbares oder doppelte Aufrufe verschwendet – am meisten in
Szenen mit vielen verdeckten Entities oder Partikeln.

## Verträglichkeit

- Ist **Sodium** (oder Iris, Embeddium, …) installiert, schaltet sich CPVP Boost von selbst ab: Diese Mods
  ersetzen denselben Teil des Renderers und haben ihr eigenes Culling. Minecraft startet ganz normal.
- Die CI lässt zusätzlich alle In-Game-Tests von CPVP Essentials mit installiertem CPVP Boost laufen.
- Schlägt ein Eingriff wegen einer anderen Mod fehl, startet das Spiel trotzdem – die betroffene Optimierung
  fällt dann einfach weg.

## Datenschutz

CPVP Boost hat keinen Netzwerkzugriff und sammelt nichts: keine Telemetrie, keine Statistiken, die das Spiel
verlassen. Die einzige Datei, die die Mod schreibt, ist ihre eigene Einstellungsdatei.

## Einstellungen

`config/cpvp-boost.json` der Instanz – alle Schalter sind standardmäßig an:

```json
{
  "entityCulling": true,
  "particleCulling": true,
  "fastChunkRendering": true
}
```

Im CPVP Launcher stehen die Schalter in den Einstellungen der Instanz unter **FPS-Boost**. Die Mod liest die Datei
jede Sekunde neu ein, Änderungen gelten also auch während das Spiel läuft.

## Bauen & testen

```bash
./gradlew build                        # build/libs/cpvp-boost-<version>.jar
xvfb-run -a ./gradlew runClientGameTest   # echte In-Game-Tests + Benchmark (Linux ohne Bildschirm)
```

Screenshots landen in `build/run/clientGameTest/screenshots`, die Messwerte in
`build/run/clientGameTest/cpvp-boost-benchmark.txt`.

## Minecraft 26.4

Die Version für 26.4 liegt in `versions/26.4` (Java 25) und teilt sich die Quelldateien mit 1.21.11. Entity- und
Partikel-Culling funktionieren dort genauso (dieselben In-Game-Tests: 86 → 5 gezeichnete Entities, Screenshots
pixelgleich). Das schnelle Chunk-Rendering gibt es auf 26.4 nicht: Mojang hat die Render-Engine ersetzt (neues
Backend für OpenGL und Vulkan), der Schalter `fastChunkRendering` hat dort keine Wirkung.

In 26.4 lassen sich mitten in einem Bild keine zusätzlichen Bilder rendern, deshalb misst der Benchmark dort die
CPU-Zeit, in der das Spiel ein Bild vorbereitet (was gezeichnet wird). „Mob-Farm“ mit 486 Entities hinter der
Wand: **1,09 ms → 0,31 ms** pro Bild (415 → 5 Entities).

```bash
cd versions/26.4 && ./gradlew build
SDL_VIDEO_FORCE_EGL=1 xvfb-run -a ./gradlew runClientGameTest
```

## Lizenz

MIT
