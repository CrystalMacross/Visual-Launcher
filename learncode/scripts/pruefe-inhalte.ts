/**
 * Statische Prüfung aller Lektionen (ohne Browser): findet Tippfehler in den Inhalten,
 * bevor ein Lernender darüber stolpert.   Aufruf: npm run test:inhalt
 */
import { kurse } from '../src/content';
import type { Lektion, Sprache, Test } from '../src/types';

const probleme: string[] = [];
const fehler = (l: Lektion, text: string) => probleme.push(`${l.id}: ${text}`);

const erlaubt: Record<Sprache, Test['typ'][]> = {
  python: ['ausgabe_gleich', 'ausgabe_enthaelt', 'ausgabe_regex', 'zeilen', 'code_regex', 'aufruf', 'variante'],
  javascript: ['ausgabe_gleich', 'ausgabe_enthaelt', 'ausgabe_regex', 'zeilen', 'code_regex', 'aufruf', 'variante'],
  rust: ['ausgabe_gleich', 'ausgabe_enthaelt', 'ausgabe_regex', 'zeilen', 'code_regex', 'variante'],
  html: ['code_regex', 'html_element', 'html_attr', 'css'],
};

const ids = new Set<string>();
let lektionen = 0;
let tests = 0;

for (const k of kurse) {
  for (const l of k.lektionen) {
    lektionen++;
    if (ids.has(l.id)) fehler(l, 'ID kommt doppelt vor');
    ids.add(l.id);

    // Erklärungen: Zeilenbereiche gültig, nicht überlappend
    const zeilen = l.beispiel.code.split('\n').length;
    const belegt = new Map<number, number>();
    l.beispiel.erklaerungen.forEach((e, i) => {
      const [von, bis] = Array.isArray(e.z) ? e.z : [e.z, e.z];
      if (von < 1 || bis > zeilen || von > bis) fehler(l, `Erklärung ${i + 1}: Zeilen ${von}–${bis} liegen außerhalb des Beispiels (${zeilen} Zeilen)`);
      for (let z = von; z <= bis; z++) {
        if (belegt.has(z)) fehler(l, `Erklärung ${i + 1} überlappt mit Erklärung ${belegt.get(z)! + 1} in Zeile ${z}`);
        belegt.set(z, i);
      }
    });
    if (l.beispiel.erklaerungen.length < 2) fehler(l, 'Weniger als 2 Erklärungen');

    if (l.aufgabe.tests.length === 0) fehler(l, 'Keine Tests');
    if (l.aufgabe.tipps.length < 2) fehler(l, 'Weniger als 2 Tipps');
    if (l.aufgabe.startcode.trim() === l.aufgabe.loesung.trim()) fehler(l, 'Startcode und Lösung sind gleich');
    if (!l.aufgabe.text || !l.intro) fehler(l, 'Text oder Intro fehlt');

    for (const t of l.aufgabe.tests) {
      tests++;
      if (!erlaubt[k.sprache].includes(t.typ)) fehler(l, `Testtyp „${t.typ}“ ist für ${k.sprache} nicht erlaubt`);
      if (!t.ziel) fehler(l, `Test ${t.typ} ohne Ziel-Text`);
      try {
        if (t.typ === 'ausgabe_regex' || t.typ === 'code_regex') new RegExp(t.muster, t.flags);
        if (t.typ === 'html_element' && t.text) new RegExp(t.text);
        if (t.typ === 'html_attr' && t.wert) new RegExp(t.wert, 'i');
        if (t.typ === 'variante') {
          const re = new RegExp(t.ersetze.muster, t.ersetze.flags);
          if (!re.test(l.aufgabe.startcode)) fehler(l, `variante: Muster „${t.ersetze.muster}“ passt nicht auf den Startcode`);
          if (!re.test(l.aufgabe.loesung)) fehler(l, `variante: Muster „${t.ersetze.muster}“ passt nicht auf die Lösung`);
        }
      } catch (e) {
        fehler(l, `Ungültiges Regex in Test „${t.ziel}“: ${(e as Error).message}`);
      }
    }
  }
}

console.log(`${kurse.length} Kurse, ${lektionen} Lektionen, ${tests} Tests geprüft.`);
if (probleme.length) {
  console.error(`\n${probleme.length} Problem(e):\n- ${probleme.join('\n- ')}`);
  process.exit(1);
}
console.log('✓ Inhalte sind in Ordnung.');
