import type { RunResult, StatusFn } from '../types';

/**
 * Rust läuft nicht im Browser (der Compiler ist zu groß). Der Code wird an den offiziellen
 * Rust Playground geschickt, dort kompiliert und ausgeführt. Mit VITE_RUST_ENDPOINT
 * lässt sich ein eigener Server (gleiches Format) eintragen.
 */
const ENDPOINT: string = import.meta.env.VITE_RUST_ENDPOINT || 'https://play.rust-lang.org/execute';

interface PlaygroundAntwort {
  success?: boolean;
  exitDetail?: string;
  stdout?: string;
  stderr?: string;
  error?: string;
}

function bereinige(stderr: string): string {
  return stderr
    .split('\n')
    .filter(
      (z) =>
        !/^\s*(Compiling|Finished|Running|Blocking|Downloading|Downloaded|Updating)\b/.test(z) &&
        !/^error: could not compile/.test(z) &&
        !/^For more information about this error/.test(z) &&
        !/^note: run with `RUST_BACKTRACE/.test(z) &&
        !/^warning: `playground`/.test(z),
    )
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

export async function runRust(code: string, onStatus?: StatusFn): Promise<RunResult> {
  onStatus?.('Rust wird kompiliert (dauert 1–3 Sekunden) …');
  const abbruch = new AbortController();
  const timer = setTimeout(() => abbruch.abort(), 30_000);
  try {
    const res = await fetch(ENDPOINT, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ channel: 'stable', mode: 'debug', edition: '2021', crateType: 'bin', tests: false, backtrace: false, code }),
      signal: abbruch.signal,
    });
    // Auch bei HTTP-Fehlern steht die Ursache meist als JSON im Body. Wichtigster Fall: Der Server bricht
    // Programme nach ca. 10 Sekunden mit 500 + „The operation timed out“ ab – das ist ein Fehler im Programm
    // des Lernenden (Endlosschleife), kein Serverproblem.
    let d: PlaygroundAntwort = {};
    try {
      d = (await res.json()) as PlaygroundAntwort;
    } catch {
      /* kein JSON – ist unten abgedeckt */
    }
    if (/timed out|deadline/i.test(d.error ?? '')) {
      return {
        ok: false, stdout: '', art: 'timeout',
        fehler: 'Zeitüberschreitung: Dein Programm läuft zu lange (der Server bricht nach ca. 10 Sekunden ab). Steckt eine Endlosschleife drin?',
      };
    }
    if (!res.ok) {
      return {
        ok: false, stdout: '', art: 'netz',
        fehler: `Der Rust-Server hat mit Fehler ${res.status} geantwortet${d.error ? ` („${d.error}“)` : ''}. Bitte versuche es in einem Moment noch einmal.`,
      };
    }
    if (d.error) return { ok: false, stdout: '', art: 'netz', fehler: `Der Rust-Server meldet: ${d.error}` };

    const stdout = (d.stdout ?? '').replace(/\n$/, '');
    const stderr = d.stderr ?? '';
    if (d.success) return { ok: true, stdout };

    if (/signal: 9|SIGKILL|timed out/i.test(`${d.exitDetail ?? ''} ${stderr}`) && !/error(\[E\d+\])?:/.test(stderr)) {
      return { ok: false, stdout, art: 'timeout', fehler: 'Zeitüberschreitung: Dein Programm läuft zu lange oder braucht zu viel Speicher.' };
    }
    // Zeile des Compilerfehlers („--> src/main.rs:3:5“) oder des Absturzes („panicked at src/main.rs:5:21“)
    const zeile = Number(stderr.match(/(?:-->\s*|panicked at )src\/main\.rs:(\d+):/)?.[1]) || undefined;
    const paniert = /panicked at/.test(stderr);
    return { ok: false, stdout, art: paniert ? 'laufzeit' : 'compile', fehler: bereinige(stderr) || 'Unbekannter Fehler.', zeile };
  } catch (e) {
    const abgebrochen = (e as Error).name === 'AbortError';
    return {
      ok: false, stdout: '', art: 'netz',
      fehler: abgebrochen
        ? 'Der Rust-Server antwortet nicht (Zeitüberschreitung). Versuche es gleich noch einmal.'
        : 'Keine Verbindung zum Rust-Server. Rust-Code wird online kompiliert – bitte prüfe deine Internetverbindung.',
    };
  } finally {
    clearTimeout(timer);
  }
}
