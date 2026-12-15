/* LearnCode – Python-Runner (Pyodide = CPython als WebAssembly). Läuft als Modul-Worker, damit die Seite nie hängt. */
import { loadPyodide } from './pyodide/pyodide.mjs';

const basis = new URL('pyodide/', self.location.href).href;
let pyodidePromise = null;

function laden() {
  if (!pyodidePromise) pyodidePromise = loadPyodide({ indexURL: basis });
  return pyodidePromise;
}

function zeilenSammler(ausgeben) {
  const dec = new TextDecoder();
  let bytes = [];
  const leeren = () => {
    ausgeben(dec.decode(new Uint8Array(bytes)));
    bytes = [];
  };
  return {
    byte: (b) => (b === 10 ? leeren() : bytes.push(b)),
    rest: () => bytes.length && leeren(),
  };
}

// Aus dem langen Pyodide-Traceback nur das Wichtige für Lernende herausziehen.
function bereinige(meldung) {
  const zeilen = String(meldung).replace(/\s+$/, '').split('\n');
  const letzte = zeilen[zeilen.length - 1] || '';
  let zeile = null;
  for (const z of zeilen) {
    const m = z.match(/File "<exec>", line (\d+)/);
    if (m) zeile = Number(m[1]);
  }
  const m = letzte.match(/^(\w+(?:Error|Exception|Exit|Interrupt)?)(?::\s*(.*))?$/);
  return { text: letzte, zeile, name: m ? m[1] : 'Error' };
}

self.onmessage = async (e) => {
  const { id, typ, code } = e.data;
  try {
    const py = await laden();
    if (typ === 'init') {
      self.postMessage({ id, art: 'fertig', ok: true });
      return;
    }
    const senden = (art, text) => self.postMessage({ id, art, text });
    // Zeilenweise sammeln. Der „batched“-Modus von Pyodide würde eine unvollständige letzte Zeile
    // (z. B. print("a", end="")) zurückhalten – deshalb zerlegen wir die Bytes selbst.
    const aus = zeilenSammler((t) => senden('out', t));
    const fehl = zeilenSammler((t) => senden('err', t));
    py.setStdout({ raw: aus.byte });
    py.setStderr({ raw: fehl.byte });
    py.setStdin({ stdin: () => null });
    const ns = py.globals.get('dict')();
    let ergebnis;
    try {
      await py.runPythonAsync(code, { globals: ns, filename: '<exec>' });
      ergebnis = { ok: true };
    } catch (err) {
      const b = bereinige(err && err.message ? err.message : err);
      ergebnis = { ok: false, text: b.text, zeile: b.zeile, name: b.name };
    }
    // Angefangene Zeilen vor der Fertig-Meldung ausgeben.
    try { py.runPython('import sys\nsys.stdout.flush()\nsys.stderr.flush()'); } catch (_) { /* egal */ }
    aus.rest();
    fehl.rest();
    ns.destroy();
    self.postMessage(Object.assign({ id, art: 'fertig' }, ergebnis));
  } catch (err) {
    self.postMessage({ id, art: 'ladefehler', text: String((err && err.message) || err) });
  }
};
