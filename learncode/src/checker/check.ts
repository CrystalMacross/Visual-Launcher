import type { Lektion, RunResult, Sprache, Test, StatusFn } from '../types';
import { fuehreAus } from '../runners';
import { mitHtmlDokument } from '../runners/htmlRunner';
import { ohneKommentare } from './kommentare';

export interface Ergebnis {
  ok: boolean;
  hinweis?: string;
}

export interface Pruefung {
  bestanden: boolean;
  /** Ergebnis des Programmlaufs (bei HTML null). Enthält ggf. den Fehler, der die Prüfung verhindert hat. */
  lauf: RunResult | null;
  ergebnisse: Ergebnis[];
}

/** Zeilenenden vereinheitlichen, Leerzeichen am Zeilenende und leere Ränder entfernen. */
export function norm(s: string): string {
  return s
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((z) => z.replace(/\s+$/, ''))
    .join('\n')
    .trim();
}

const gut: Ergebnis = { ok: true };
const schlecht = (t: Test, extra?: string): Ergebnis => ({
  ok: false,
  hinweis: [t.hinweis, extra].filter(Boolean).join(' ') || undefined,
});

function regex(muster: string, flags?: string): RegExp {
  return new RegExp(muster, flags ?? '');
}

/** Prüft eine Lösung. Für Programmiersprachen wird der Code ausgeführt, für HTML die Seite untersucht. */
export async function pruefeAufgabe(sprache: Sprache, lektion: Lektion, code: string, status?: StatusFn): Promise<Pruefung> {
  const tests = lektion.aufgabe.tests;

  if (sprache === 'html') {
    status?.('Prüfe deine Seite …');
    const ergebnisse = await mitHtmlDokument(code, (doc) => tests.map((t) => testeHtml(t, doc, code)));
    return { bestanden: ergebnisse.every((e) => e.ok), lauf: null, ergebnisse };
  }

  const basis = await fuehreAus(sprache, code, status);
  if (!basis.ok) {
    // Das Programm läuft nicht – alle Ziele sind offen. Der Fehler wird dem Lernenden angezeigt.
    return { bestanden: false, lauf: basis, ergebnisse: tests.map(() => ({ ok: false })) };
  }

  status?.('Prüfe deine Lösung …');
  const ergebnisse: Ergebnis[] = [];
  for (const t of tests) ergebnisse.push(await testeProgramm(t, sprache, code, basis, status));
  return { bestanden: ergebnisse.every((e) => e.ok), lauf: basis, ergebnisse };
}

async function testeProgramm(t: Test, sprache: Sprache, code: string, basis: RunResult, status?: StatusFn): Promise<Ergebnis> {
  const ausgabe = norm(basis.stdout);
  switch (t.typ) {
    case 'ausgabe_gleich':
      return ausgabe === norm(t.wert) ? gut : schlecht(t);
    case 'ausgabe_enthaelt':
      return ausgabe.includes(t.wert) ? gut : schlecht(t);
    case 'ausgabe_regex':
      return regex(t.muster, t.flags).test(ausgabe) ? gut : schlecht(t);
    case 'zeilen': {
      const n = ausgabe === '' ? 0 : ausgabe.split('\n').filter((z) => z.trim() !== '').length;
      return n >= (t.min ?? 0) && n <= (t.max ?? Infinity) ? gut : schlecht(t);
    }
    case 'code_regex':
      return regex(t.muster, t.flags).test(ohneKommentare(code, sprache)) ? gut : schlecht(t);
    case 'aufruf': {
      status?.('Teste deine Funktion …');
      const r = await fuehreAus(sprache, `${code}\n${t.code}`);
      if (!r.ok) return schlecht(t, r.fehler && `Beim Testen ist ein Fehler aufgetreten: ${r.fehler}`);
      // Nur die zusätzliche Ausgabe des Testaufrufs vergleichen.
      const rest = r.stdout.startsWith(basis.stdout) ? r.stdout.slice(basis.stdout.length) : r.stdout;
      return norm(rest) === norm(t.erwartet) ? gut : schlecht(t);
    }
    case 'variante': {
      status?.('Teste weitere Werte …');
      const re = regex(t.ersetze.muster, t.ersetze.flags);
      if (!re.test(code)) return schlecht(t, 'Lass die vorgegebene Zeile bitte unverändert stehen – der Test braucht sie.');
      const laeufe = await Promise.all(
        t.faelle.map(async (f) => {
          const r = await fuehreAus(sprache, code.replace(re, () => f.durch));
          return { r, f };
        }),
      );
      for (const { r, f } of laeufe) {
        if (!r.ok) return schlecht(t, r.fehler && `Beim Testen ist ein Fehler aufgetreten: ${r.fehler}`);
        if (norm(r.stdout) !== norm(f.erwartet)) return schlecht(t);
      }
      return gut;
    }
    default:
      return schlecht(t, 'Dieser Test passt nicht zu dieser Sprache.');
  }
}

/** Wandelt einen CSS-Wert in die Form um, die der Browser in getComputedStyle liefert (z. B. red → rgb(255, 0, 0)). */
function normalisiere(doc: Document, eigenschaft: string, wert: string): string {
  const el = doc.createElement('div');
  doc.body.appendChild(el);
  el.style.setProperty(eigenschaft, wert);
  const v = doc.defaultView!.getComputedStyle(el).getPropertyValue(eigenschaft);
  el.remove();
  return v;
}

function kanaele(farbe: string): [number, number, number] | null {
  const m = farbe.match(/rgba?\(\s*(\d+(?:\.\d+)?)[,\s]+(\d+(?:\.\d+)?)[,\s]+(\d+(?:\.\d+)?)/);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}

function testeHtml(t: Test, doc: Document, code: string): Ergebnis {
  try {
    switch (t.typ) {
      case 'code_regex':
        return regex(t.muster, t.flags).test(ohneKommentare(code, 'html')) ? gut : schlecht(t);
      case 'html_element': {
        const treffer = [...doc.querySelectorAll(t.selector)].filter((el) => !t.text || regex(t.text).test(el.textContent ?? ''));
        return treffer.length >= (t.min ?? 1) ? gut : schlecht(t);
      }
      case 'html_attr': {
        const ok = [...doc.querySelectorAll(t.selector)].some((el) => {
          const w = el.getAttribute(t.attr);
          return w !== null && (!t.wert || regex(t.wert, 'i').test(w));
        });
        return ok ? gut : schlecht(t);
      }
      case 'css': {
        const el = doc.querySelector(t.selector);
        if (!el) return schlecht(t, `Es gibt kein Element, das zu „${t.selector}“ passt.`);
        const wert = doc.defaultView!.getComputedStyle(el).getPropertyValue(t.eigenschaft).trim();
        if (t.gleich && !t.gleich.some((g) => normalisiere(doc, t.eigenschaft, g) === wert)) return schlecht(t);
        if (t.nicht !== undefined && normalisiere(doc, t.eigenschaft, t.nicht) === wert) return schlecht(t);
        if (t.min !== undefined && !(parseFloat(wert) >= t.min)) return schlecht(t);
        if (t.farbe) {
          const k = kanaele(wert);
          if (!k) return schlecht(t);
          const [r, g, b] = k;
          const dominant = t.farbe === 'rot' ? r > g + 30 && r > b + 30 : t.farbe === 'gruen' ? g > r + 30 && g > b + 30 : b > r + 30 && b > g + 30;
          if (!dominant) return schlecht(t);
        }
        return gut;
      }
      default:
        return schlecht(t, 'Dieser Test passt nicht zu HTML.');
    }
  } catch {
    return schlecht(t, 'Der Test konnte nicht ausgeführt werden (ungültiges Muster oder Selektor).');
  }
}
