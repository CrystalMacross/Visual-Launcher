import type { RunResult, StatusFn } from '../types';
import { assetUrl } from './assets';

const MAX_ZEILEN = 2000;

/** Führt JavaScript in einem Web Worker aus. Endlosschleifen werden nach dem Timeout abgebrochen. */
export function runJs(code: string, onStatus?: StatusFn, timeoutMs = 4000): Promise<RunResult> {
  onStatus?.('Läuft …');
  return new Promise((resolve) => {
    const worker = new Worker(assetUrl('js-worker.js'));
    const out: string[] = [];
    const err: string[] = [];
    let fertig = false;

    const ende = (r: Omit<RunResult, 'stdout' | 'stderr'>) => {
      if (fertig) return;
      fertig = true;
      clearTimeout(timer);
      worker.terminate();
      resolve({ ...r, stdout: out.join('\n'), stderr: err.length ? err.join('\n') : undefined });
    };

    const timer = setTimeout(
      () =>
        ende({
          ok: false,
          art: 'timeout',
          fehler:
            'Zeitüberschreitung: Dein Programm läuft zu lange. Steckt eine Endlosschleife drin? (Prüfe, ob sich die Schleifenbedingung irgendwann ändert.)',
        }),
      timeoutMs,
    );

    worker.onmessage = (e: MessageEvent) => {
      const m = e.data as { art: string; text?: string; ok?: boolean; fehlerArt?: 'syntax' | 'laufzeit'; name?: string };
      if (m.art === 'out') {
        out.push(m.text ?? '');
        if (out.length > MAX_ZEILEN) ende({ ok: false, art: 'laufzeit', fehler: 'Zu viele Ausgabezeilen – läuft eine Schleife endlos?' });
      } else if (m.art === 'err') {
        err.push(m.text ?? '');
      } else if (m.art === 'fehler') {
        err.push(m.text ?? '');
      } else if (m.art === 'fertig') {
        if (m.ok) ende({ ok: true });
        else ende({ ok: false, art: m.fehlerArt ?? 'laufzeit', fehler: `${m.name ?? 'Error'}: ${m.text ?? ''}` });
      }
    };
    worker.onerror = (e) => ende({ ok: false, art: 'laufzeit', fehler: e.message || 'Der JavaScript-Runner ist abgestürzt.' });
    worker.postMessage({ code });
  });
}
