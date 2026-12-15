import type { RunResult, StatusFn } from '../types';
import { assetUrl } from './assets';

interface Nachricht {
  id: number;
  art: 'out' | 'err' | 'fertig' | 'ladefehler';
  text?: string;
  ok?: boolean;
  zeile?: number | null;
  name?: string;
}

const MAX_ZEILEN = 2000;
let worker: Worker | null = null;
let bereit: Promise<void> | null = null;
let naechsteId = 1;
const handler = new Map<number, (m: Nachricht) => void>();
let kette: Promise<unknown> = Promise.resolve();

function neuerWorker(): Worker {
  // Pyodide 3.14 benötigt einen Modul-Worker (kein „classic“ Worker).
  const w = new Worker(assetUrl('python-worker.js'), { type: 'module' });
  w.onmessage = (e: MessageEvent<Nachricht>) => handler.get(e.data.id)?.(e.data);
  w.onerror = () => {
    for (const h of [...handler.values()]) h({ id: 0, art: 'ladefehler', text: 'Der Python-Runner konnte nicht gestartet werden.' });
  };
  return w;
}

function beenden() {
  worker?.terminate();
  worker = null;
  bereit = null;
  handler.clear();
}

type Antwort = Nachricht | 'timeout' | 'zuviel';

/** Schickt eine Aufgabe an den Worker. `beiAusgabe` darf `true` zurückgeben, um abzubrechen. */
function anfrage(
  nachricht: { typ: 'init' | 'run'; code?: string },
  timeoutMs: number,
  beiAusgabe?: (m: Nachricht) => boolean | void,
): Promise<Antwort> {
  return new Promise((resolve) => {
    if (!worker) worker = neuerWorker();
    const id = naechsteId++;
    const abschluss = (a: Antwort) => {
      clearTimeout(timer);
      handler.delete(id);
      resolve(a);
    };
    const timer = setTimeout(() => abschluss('timeout'), timeoutMs);
    handler.set(id, (m) => {
      if (m.art === 'out' || m.art === 'err') {
        if (beiAusgabe?.(m)) abschluss('zuviel');
        return;
      }
      abschluss(m);
    });
    worker.postMessage({ id, ...nachricht });
  });
}

async function sicherBereit(onStatus?: StatusFn): Promise<void> {
  if (!bereit) {
    onStatus?.('Python wird geladen – das passiert nur beim ersten Mal (ca. 10 MB) …');
    const p = anfrage({ typ: 'init' }, 120_000).then((a) => {
      if (a === 'timeout') {
        beenden();
        throw new Error('Python konnte nicht rechtzeitig geladen werden. Bitte lade die Seite neu und versuche es noch einmal.');
      }
      if (a === 'zuviel') return;
      if (a.art === 'ladefehler') {
        beenden();
        throw new Error(a.text ?? 'Python konnte nicht geladen werden.');
      }
    });
    bereit = p;
    p.catch(() => {
      if (bereit === p) bereit = null;
    });
  }
  await bereit;
}

/** Lädt Python schon im Hintergrund, damit der erste Lauf schnell ist. */
export function pythonVorwaermen(): void {
  void sicherBereit().catch(() => undefined);
}

async function laufen(code: string, onStatus?: StatusFn): Promise<RunResult> {
  try {
    await sicherBereit(onStatus);
  } catch (e) {
    return { ok: false, stdout: '', art: 'netz', fehler: (e as Error).message };
  }
  onStatus?.('Läuft …');
  const out: string[] = [];
  const err: string[] = [];
  const a = await anfrage({ typ: 'run', code }, 8000, (m) => {
    (m.art === 'out' ? out : err).push(m.text ?? '');
    return out.length > MAX_ZEILEN;
  });
  const stdout = out.join('\n');
  const stderr = err.length ? err.join('\n') : undefined;
  if (a === 'timeout') {
    beenden();
    return {
      ok: false, stdout, stderr, art: 'timeout',
      fehler: 'Zeitüberschreitung: Dein Programm läuft zu lange. Steckt eine Endlosschleife drin? (Prüfe, ob sich die Schleifenbedingung irgendwann ändert.)',
    };
  }
  if (a === 'zuviel') {
    beenden();
    return { ok: false, stdout, stderr, art: 'laufzeit', fehler: 'Zu viele Ausgabezeilen – läuft eine Schleife endlos?' };
  }
  if (a.art === 'ladefehler') {
    beenden();
    return { ok: false, stdout, stderr, art: 'netz', fehler: a.text };
  }
  if (a.ok) return { ok: true, stdout, stderr };
  const syntax = a.name === 'SyntaxError' || a.name === 'IndentationError' || a.name === 'TabError';
  return { ok: false, stdout, stderr, art: syntax ? 'syntax' : 'laufzeit', fehler: a.text, zeile: a.zeile ?? undefined };
}

/** Führt Python-Code aus (Pyodide im Web Worker). Läufe werden nacheinander abgearbeitet. */
export function runPython(code: string, onStatus?: StatusFn): Promise<RunResult> {
  const lauf = kette.then(() => laufen(code, onStatus));
  kette = lauf.catch(() => undefined);
  return lauf;
}
