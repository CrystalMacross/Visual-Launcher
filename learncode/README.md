# LearnCode

**Programmieren lernen in Python, JavaScript, HTML & CSS und Rust.**
Jede Lektion läuft gleich ab:

1. **Beispiel** ansehen (mit Syntax-Hervorhebung) und direkt ausführen
2. **Erklärung** Zeile für Zeile – ein Klick auf eine Erklärung markiert die passenden Zeilen im Code (und umgekehrt)
3. **Nachmachen:** eine ähnliche Aufgabe im eigenen Editor lösen
4. **Prüfen:** der Code wird ausgeführt und gegen die Ziele der Aufgabe geprüft – mit Tipps, Fehlererklärungen auf Deutsch und einer Lösung zum Nachschauen

Der Fortschritt und der Code, an dem man gerade arbeitet, werden im Browser gespeichert (`localStorage`). Es gibt einen Hell- und einen Dunkelmodus.

| Sprache | Lektionen | Wird ausgeführt über |
|---|---|---|
| Python | 8 | Pyodide (CPython als WebAssembly) im Web Worker – komplett offline |
| JavaScript | 8 | Web Worker im Browser – komplett offline |
| HTML & CSS | 8 | Live-Vorschau im iframe; geprüft wird die gerenderte Seite – komplett offline |
| Rust | 10 | Online-Compiler ([Rust Playground](https://play.rust-lang.org)) – **braucht Internet** |

## Starten

Voraussetzung: Node.js 20.19+ oder 22.12+ (Anforderung von Vite 8).

```bash
cd learncode
npm install        # installiert alles und kopiert die Python-Laufzeit nach public/pyodide
npm run dev        # Entwicklungsserver, http://localhost:5173
```

```bash
npm run build      # Produktions-Build nach dist/
npm run preview    # den Build lokal ansehen
```

> `dist/index.html` lässt sich **nicht** per Doppelklick (`file://`) öffnen – Browser erlauben dort keine Web Worker.
> Entweder `npm run preview` benutzen oder `dist/` auf einen beliebigen Webserver legen (z. B. GitHub Pages, siehe unten).

## Tests

```bash
npm run test:inhalt   # prüft alle Lektionen statisch (Zeilenbereiche, Regex, Startcode ≠ Lösung …)
```

Auf GitHub führt `.github/workflows/learncode-ci.yml` bei jedem Pull Request und jedem Push auf `main` automatisch `test:inhalt` und den Build
(inkl. Typprüfung) aus und stellt sicher, dass die Worker- und Python-Dateien im Build liegen. Der Browser-Test unten läuft nur lokal.

```bash
npm i -D playwright && npx playwright install chromium   # einmalig
npm run build && npm run test:e2e
```

`test:e2e` spielt **jede Lektion wie ein Lernender im echten Browser** durch: Beispiel ausführen → Startcode muss *durchfallen* → Lösung muss *bestehen*.
Dazu kommen Verhaltenstests (Endlosschleifen, Fehlererklärungen, Live-Vorschau, Entwurf bleibt erhalten).
Für Rust ersetzt der Test den Online-Compiler durch dein lokales `rustc` (Antwortformat wie der echte Server). Mit
`E2E_RUST=echt E2E_KURS=rust npm run test:e2e` läuft er stattdessen gegen den echten Playground – bitte sparsam, das sind viele Anfragen.
`E2E_KURS=python,html` beschränkt den Lauf auf bestimmte Kurse.

## Aufbau

```
learncode/
├── public/
│   ├── js-worker.js        führt JavaScript im Web Worker aus (console.log-Ausgabe, Timeout)
│   ├── python-worker.js    startet Pyodide im Modul-Worker
│   ├── bilder/             Bilder für die HTML-Lektionen (<img src="bilder/katze.svg">)
│   └── pyodide/            wird von scripts/copy-pyodide.mjs erzeugt (nicht eingecheckt)
├── scripts/                copy-pyodide, pruefe-inhalte (statisch), e2e (Browser)
└── src/
    ├── content/            ★ die Lektionen: python.ts, javascript.ts, html.ts, rust.ts
    ├── runners/            führt Code aus (js, python, rust, html)
    ├── checker/            prüft Lösungen (check.ts) und erklärt Fehler auf Deutsch (errors.ts)
    ├── components/         Editor, Code-Anzeige mit Markierungen, Ausgabe, Zielliste …
    ├── pages/              Start, Kursübersicht, Lektion
    └── store/progress.ts   Fortschritt und Entwürfe (localStorage)
```

## Eine Lektion hinzufügen

Lektionen sind einfache TypeScript-Objekte in `src/content/<sprache>.ts` (Typen: `src/types.ts`). Code-Beispiele schreibt man mit
`L('Zeile 1', 'Zeile 2', …)` – das vermeidet Escape-Probleme mit Backticks und `${…}`.

```ts
{
  id: 'py-beispiel',
  kapitel: 'Die ersten Schritte',
  titel: 'Mein Thema',
  intro: 'Kurze Einführung. `code` und **fett** funktionieren.',
  beispiel: {
    code: L('print("Hallo")'),
    erklaerungen: [{ z: 1, text: 'Erklärt Zeile 1.' }],      // z: 3 oder z: [3, 5] für mehrere Zeilen
  },
  aufgabe: {
    text: 'Was der Lernende tun soll.',
    startcode: L('# Los geht’s', ''),
    tests: [
      { typ: 'ausgabe_gleich', wert: 'Hallo', ziel: 'Die Ausgabe lautet „Hallo“', hinweis: 'Tipp, wenn es fehlschlägt' },
    ],
    tipps: ['Erster Tipp', 'Zweiter Tipp'],
    loesung: L('print("Hallo")'),
  },
}
```

**Geprüft wird nicht der Code-Wortlaut, sondern das Ergebnis** – so gibt es mehrere richtige Lösungen. Verfügbare Tests:

| Test | Prüft |
|---|---|
| `ausgabe_gleich` / `ausgabe_enthaelt` / `ausgabe_regex` | die Ausgabe des Programms |
| `zeilen` | Anzahl der Ausgabezeilen (`min`, `max`) |
| `code_regex` | ob bestimmte Konstrukte im Code vorkommen (Kommentare werden ignoriert) |
| `aufruf` (Python, JS) | hängt z. B. `print(f(4))` an den Code und vergleicht die Ausgabe – für Funktionen |
| `variante` (Python, JS, Rust) | ändert per Regex einen Startwert (z. B. `alter = 8`), führt neu aus und vergleicht – gegen „geschummelte“ Lösungen |
| `html_element`, `html_attr`, `css` (HTML) | die gerenderte Seite: Elemente, Attribute, berechnete CSS-Werte |

Danach `npm run test:inhalt` und `npm run test:e2e` laufen lassen – der E2E-Test stellt sicher, dass dein Startcode **nicht** besteht und deine Lösung **besteht**.

## Eine Sprache hinzufügen

1. `src/types.ts`: `Sprache` um den neuen Namen erweitern
2. `src/runners/`: einen Runner schreiben, der `Promise<RunResult>` liefert, und in `runners/index.ts` eintragen
   (für Java/C++ bietet sich ein Dienst wie Judge0 an – `rustRunner.ts` zeigt das Prinzip)
3. `src/components/cm.ts`: die CodeMirror-Sprache ergänzen (`@codemirror/lang-…`)
4. `src/checker/errors.ts`: optional Fehlererklärungen
5. `src/content/<sprache>.ts` anlegen und in `src/content/index.ts` eintragen

## Rust & der Online-Compiler

Rust-Code wird per `POST https://play.rust-lang.org/execute` kompiliert und ausgeführt (1–3 Sekunden, Abbruch nach ca. 10 Sekunden).
Der Server erlaubt Anfragen aus dem Browser (CORS). Er ist ein kostenloser öffentlicher Dienst ohne Zusage zur Verfügbarkeit.
Wer einen eigenen Server mit demselben Antwortformat betreibt, trägt ihn beim Build ein:

```bash
VITE_RUST_ENDPOINT=https://mein-server.example/execute npm run build
```

## Windows-Programm (EXE)

`desktop/` ist eine kleine Electron-Hülle um die fertig gebaute App – als **Setup-Installer** (`LearnCode-Setup-x.y.z.exe`, mit Startmenü- und Desktop-Verknüpfung, Installationsordner wählbar, ohne Administratorrechte) und als **portable EXE** (ohne Installation).
Python, JavaScript und HTML laufen darin offline, Rust braucht weiterhin Internet. Der Fortschritt bleibt zwischen Starts erhalten.

**Per GitHub (empfohlen):** Actions → *LearnCode Desktop (Windows EXE)* → *Run workflow*. Die EXE liegt danach beim Lauf unter *Artifacts*.
Ein Tag wie `learncode-desktop-v1.0.0` erzeugt zusätzlich ein Release mit der EXE.

**Lokal unter Windows:**

```bash
cd learncode && npm install && npm run build
cp -r dist desktop/app          # Windows (PowerShell): Copy-Item -Recurse dist desktop/app
cd desktop && npm install
npm start                       # App im Fenster ausprobieren
npm run dist                    # baut in release/ den Installer und die portable EXE
```

Die EXE ist nicht code-signiert; Windows SmartScreen kann beim ersten Start warnen („Weitere Informationen“ → „Trotzdem ausführen“).

## Bekannte Grenzen

- `input()` (Python) wird noch nicht unterstützt – die Aufgaben arbeiten mit festen Werten.
- Rust braucht Internet. Java und C++ fehlen noch.
- Traits (Rust) sind noch nicht Teil des Kurses.
- Der Fortschritt liegt nur im jeweiligen Browser (kein Konto, kein Geräte-Sync).

## Veröffentlichen (GitHub Pages, optional)

`.github/workflows/learncode-pages.yml` baut die App und veröffentlicht sie auf GitHub Pages. Der Workflow startet nur **manuell**
(Actions → „Deploy LearnCode“ → Run workflow). Einmalig nötig: Repository → *Settings → Pages → Source: GitHub Actions*.
