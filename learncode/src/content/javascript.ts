import type { Kurs } from '../types';
import { L } from './helfer';

const K1 = 'Die ersten Schritte';
const K2 = 'Entscheidungen & Wiederholungen';
const K3 = 'Code ordnen';
const K4 = 'Daten sammeln';

const ALTER = { muster: '^(let|const|var)\\s+alter\\s*=.*$', flags: 'm' };

export const javascript: Kurs = {
  id: 'javascript',
  sprache: 'javascript',
  name: 'JavaScript',
  kuerzel: 'JS',
  beschreibung: 'Die Sprache des Webs: Läuft in jedem Browser und macht Webseiten lebendig – von kleinen Effekten bis zu ganzen Apps.',
  farbe: '#f7df1e',
  textfarbe: '#1b1b1b',
  akzentAnteil: 38,
  lektionen: [
    {
      id: 'js-ausgabe',
      kapitel: K1,
      titel: 'Text ausgeben mit console.log()',
      intro: 'Ein Programm ist eine Liste von Anweisungen, die der Computer von oben nach unten abarbeitet. Etwas anzuzeigen ist die wichtigste erste Anweisung – in JavaScript macht das `console.log()`.',
      beispiel: {
        code: L('console.log("Hallo Welt!");', 'console.log("Ich lerne JavaScript.");', 'console.log(2 + 3);'),
        erklaerungen: [
          { z: 1, text: '`console.log(...)` zeigt alles an, was in den Klammern steht. Text steht in Anführungszeichen. Am Ende einer Anweisung steht ein Semikolon `;`.' },
          { z: 2, text: 'Jedes `console.log` beginnt eine neue Zeile in der Ausgabe.' },
          { z: 3, text: 'Ohne Anführungszeichen rechnet JavaScript: `2 + 3` ergibt `5`. Gerechnet wird mit `+`, `-`, `*` (mal) und `/` (geteilt).' },
        ],
      },
      aufgabe: {
        text: 'Gib mit `console.log()` drei Zeilen aus: Zeile 1 dein Name, Zeile 2 dein Lieblingsessen (jeweils als Text) und Zeile 3 das Ergebnis von `6 * 7`.',
        startcode: L('// Schreibe hier deinen Code', ''),
        tests: [
          { typ: 'zeilen', min: 3, ziel: 'Das Programm gibt mindestens 3 Zeilen aus', hinweis: 'Du brauchst drei `console.log(...)`-Befehle – einen pro Zeile.' },
          { typ: 'ausgabe_regex', muster: '(^|\\n)42$', ziel: 'Die letzte Zeile ist das Ergebnis von `6 * 7` (also 42)', hinweis: 'Schreibe `console.log(6 * 7);` – ohne Anführungszeichen, damit JavaScript rechnet.' },
          { typ: 'code_regex', muster: '6\\s*\\*\\s*7', ziel: 'Du lässt JavaScript `6 * 7` selbst rechnen', hinweis: 'Rechne nicht im Kopf – schreibe `6 * 7` in dein `console.log`.' },
        ],
        tipps: ['Text braucht Anführungszeichen: `console.log("Mia");`. Zahlen und Rechnungen nicht.', 'Drei Zeilen Ausgabe heißt: drei `console.log`-Befehle untereinander.', 'Die letzte Zeile lautet `console.log(6 * 7);`.'],
        loesung: L('console.log("Mia");', 'console.log("Pizza");', 'console.log(6 * 7);'),
      },
    },
    {
      id: 'js-variablen',
      kapitel: K1,
      titel: 'Variablen – let und const',
      intro: 'Eine Variable ist wie eine beschriftete Schachtel: Du legst einen Wert hinein und holst ihn später über den Namen wieder heraus.',
      beispiel: {
        code: L('const name = "Mia";', 'let alter = 12;', 'console.log(name);', 'console.log("Ich bin", alter, "Jahre alt");', 'alter = alter + 1;', 'console.log("Nächstes Jahr:", alter);'),
        erklaerungen: [
          { z: 1, text: '`const` legt eine Variable an, die sich **nicht mehr ändern** lässt – ideal für Werte, die gleich bleiben.' },
          { z: 2, text: '`let` legt eine Variable an, die man **später ändern** darf.' },
          { z: 3, text: '`console.log(name)` zeigt den **Inhalt** der Variable („Mia“), nicht das Wort `name`.' },
          { z: 4, text: '`console.log` kann mehrere Dinge auf einmal zeigen, getrennt durch Kommas – mit einem Leerzeichen dazwischen.' },
          { z: 5, text: 'Erst wird rechts gerechnet (`12 + 1`), dann kommt das Ergebnis zurück in `alter`. Bei einer `const`-Variable wäre das ein Fehler.' },
          { z: 6, text: 'Jetzt steht die 13 in `alter`.' },
        ],
      },
      aufgabe: {
        text: 'Lege mit `const` die Variable `stadt` (deine Stadt) und mit `let` die Variable `punkte` (Wert `10`) an. Erhöhe `punkte` um 5 und gib beide in einer Zeile aus: erst `stadt`, dann `punkte`.',
        startcode: L('// Lege hier deine Variablen an', ''),
        tests: [
          { typ: 'code_regex', muster: '\\bconst\\s+stadt\\b', ziel: 'Du hast `stadt` mit `const` angelegt' },
          { typ: 'code_regex', muster: '\\blet\\s+punkte\\s*=\\s*10\\b', ziel: 'Du hast `punkte` mit `let` und dem Wert 10 angelegt' },
          { typ: 'code_regex', muster: 'punkte\\s*(\\+=\\s*5|=\\s*punkte\\s*\\+\\s*5)', ziel: 'Du erhöhst `punkte` um 5', hinweis: 'Zum Beispiel: `punkte = punkte + 5;`' },
          { typ: 'ausgabe_regex', muster: '^\\S.* 15$', ziel: 'Es erscheint eine Zeile mit der Stadt und danach der Zahl 15', hinweis: '`console.log(stadt, punkte);` zeigt beide Werte in einer Zeile.' },
        ],
        tipps: ['`const stadt = "Berlin";` und `let punkte = 10;`', 'Zum Erhöhen: `punkte = punkte + 5;`', 'Gib beide zusammen aus: `console.log(stadt, punkte);`'],
        loesung: L('const stadt = "Berlin";', 'let punkte = 10;', 'punkte = punkte + 5;', 'console.log(stadt, punkte);'),
      },
    },
    {
      id: 'js-datentypen',
      kapitel: K1,
      titel: 'Zahlen, Text und Rechnen',
      intro: 'JavaScript unterscheidet, ob ein Wert eine Zahl oder ein Text ist – das nennt man den **Datentyp**. Er bestimmt, was du mit dem Wert tun kannst.',
      beispiel: {
        code: L(
          'const preis = 4.5;',
          'const anzahl = 3;',
          'const gesamt = preis * anzahl;',
          'console.log(gesamt);',
          'const vorname = "Ada";',
          'console.log("Hallo " + vorname);',
          'console.log(`${anzahl} Stück kosten ${gesamt} Euro`);',
          'console.log(typeof preis);',
        ),
        erklaerungen: [
          { z: [1, 2], text: 'Zahlen sind in JavaScript immer vom Typ `number` – egal ob ganz oder mit Komma. Das Komma schreibt man als **Punkt**.' },
          { z: 3, text: 'Mit Variablen kann man rechnen. `*` bedeutet mal. Das Ergebnis (13.5) wird in `gesamt` gespeichert.' },
          { z: 4, text: 'Zeigt `13.5` an.' },
          { z: 5, text: 'Text heißt in JavaScript `string` (Zeichenkette).' },
          { z: 6, text: 'Mit `+` kann man Texte aneinanderhängen. Achte auf das Leerzeichen nach „Hallo“.' },
          { z: 7, text: 'Ein **Template-String** steht in Backticks (schräge Anführungszeichen) und setzt mit `${…}` Variablen direkt in den Text ein.' },
          { z: 8, text: '`typeof` verrät den Typ eines Werts – hier `number`.' },
        ],
      },
      aufgabe: {
        text: 'Ein Kinoticket kostet 8 Euro, es kommen 4 Personen. Lege `ticket` und `personen` an, berechne `gesamt` und gib mit einem Template-String genau diesen Satz aus: `4 Tickets kosten 32 Euro`.',
        startcode: L('// Kinotickets', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: '4 Tickets kosten 32 Euro', ziel: 'Die Ausgabe lautet genau: `4 Tickets kosten 32 Euro`', hinweis: 'So geht es: Backticks und `${personen}` bzw. `${gesamt}` im Text.' },
          { typ: 'code_regex', muster: '`[^`]*\\$\\{', ziel: 'Du benutzt einen Template-String mit Backticks und `${…}`' },
          { typ: 'code_regex', muster: '\\bticket\\s*\\*\\s*personen|\\bpersonen\\s*\\*\\s*ticket', ziel: 'JavaScript berechnet `gesamt` aus den Variablen `ticket` und `personen`', hinweis: 'Schreibe `const gesamt = ticket * personen;`' },
        ],
        tipps: ['Lege zuerst die zwei Variablen an: `const ticket = 8;` und `const personen = 4;`', '`const gesamt = ticket * personen;`', 'Der Template-String beginnt und endet mit einem Backtick – Variablen stehen in `${…}`.'],
        loesung: L('const ticket = 8;', 'const personen = 4;', 'const gesamt = ticket * personen;', 'console.log(`${personen} Tickets kosten ${gesamt} Euro`);'),
      },
    },
    {
      id: 'js-bedingungen',
      kapitel: K2,
      titel: 'Entscheidungen mit if',
      intro: 'Programme müssen Entscheidungen treffen. Dazu vergleichst du Werte: `>` größer, `<` kleiner, `>=` größer oder gleich, `===` ist gleich (drei Gleichheitszeichen!), `!==` ist nicht gleich.',
      beispiel: {
        code: L('const temperatur = 25;', '', 'if (temperatur > 30) {', '  console.log("Heiß!");', '} else if (temperatur > 18) {', '  console.log("Angenehm");', '} else {', '  console.log("Kühl");', '}'),
        erklaerungen: [
          { z: 1, text: 'Wir merken uns eine Temperatur.' },
          { z: 3, text: '`if` heißt „falls“. Die Bedingung steht in **runden Klammern**. Alles in den **geschweiften Klammern** `{ }` läuft nur, wenn sie stimmt.' },
          { z: 4, text: 'Dieser Block gehört zum `if`. Die Einrückung (2 Leerzeichen) macht den Code lesbar, ist aber nicht zwingend.' },
          { z: [5, 6], text: '`else if` („sonst falls“) prüft eine zweite Bedingung, wenn die erste nicht gestimmt hat. 25 ist größer als 18 – also erscheint „Angenehm“.' },
          { z: [7, 9], text: '`else` („sonst“) gilt, wenn keine der Bedingungen zugetroffen hat.' },
        ],
      },
      aufgabe: {
        text: 'Die Variable `alter` ist vorgegeben. Gib `Kind` aus, wenn `alter` kleiner als 13 ist, `Teenager`, wenn `alter` kleiner als 20 ist, und sonst `Erwachsen`.',
        startcode: L('let alter = 15;', '', '// Schreibe hier dein if / else if / else', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: 'Teenager', ziel: 'Bei `alter = 15` erscheint „Teenager“' },
          { typ: 'variante', ersetze: ALTER, faelle: [{ durch: 'let alter = 8;', erwartet: 'Kind' }], ziel: 'Bei `alter = 8` erscheint „Kind“', hinweis: 'Prüfe die Grenzen: `<` und `<=` machen einen Unterschied.' },
          { typ: 'variante', ersetze: ALTER, faelle: [{ durch: 'let alter = 30;', erwartet: 'Erwachsen' }], ziel: 'Bei `alter = 30` erscheint „Erwachsen“', hinweis: 'Der `else`-Zweig gilt für alles, was nicht vorher zutraf.' },
          { typ: 'code_regex', muster: '\\bif\\s*\\(', ziel: 'Du benutzt `if (…)`' },
        ],
        tipps: ['Beginne mit `if (alter < 13) {` und schreibe die Ausgabe in die Zeile darunter.', 'Für die mittlere Gruppe brauchst du `} else if (alter < 20) {`.', 'Alles andere fängt `} else {` auf. Vergiss die schließende `}` nicht!'],
        loesung: L('let alter = 15;', '', 'if (alter < 13) {', '  console.log("Kind");', '} else if (alter < 20) {', '  console.log("Teenager");', '} else {', '  console.log("Erwachsen");', '}'),
      },
    },
    {
      id: 'js-schleifen',
      kapitel: K2,
      titel: 'Schleifen – Dinge wiederholen',
      intro: 'Mit einer **Schleife** schreibst du den Code nur einmal und lässt ihn beliebig oft laufen.',
      beispiel: {
        code: L('for (let i = 1; i <= 3; i++) {', '  console.log("Runde", i);', '}', '', 'let zaehler = 3;', 'while (zaehler > 0) {', '  console.log(zaehler);', '  zaehler = zaehler - 1;', '}', 'console.log("Start!");'),
        erklaerungen: [
          { z: [1, 3], text: 'Die `for`-Schleife hat drei Teile in der Klammer: **Start** (`let i = 1`), **Bedingung** (`i <= 3` – solange sie stimmt, geht es weiter) und **Schritt** (`i++` erhöht `i` um 1). Der Block in `{ }` wird bei jedem Durchgang wiederholt.' },
          { z: 5, text: 'Wir starten bei 3.' },
          { z: [6, 9], text: 'Eine `while`-Schleife läuft, **solange** die Bedingung stimmt. Mit `zaehler = zaehler - 1` zählen wir runter – sonst würde sie nie enden (eine **Endlosschleife**!).' },
          { z: 10, text: 'Diese Zeile steht hinter der Schleife: Sie läuft erst, wenn die Schleife fertig ist.' },
        ],
      },
      aufgabe: {
        text: 'Gib mit einer `for`-Schleife die Zahlen von 1 bis 5 aus, jede in einer eigenen Zeile. Danach soll in einer letzten Zeile `Fertig!` stehen.',
        startcode: L('// Zähle von 1 bis 5', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: '1\n2\n3\n4\n5\nFertig!', ziel: 'Ausgabe: 1, 2, 3, 4, 5 – jeweils in einer Zeile – und zum Schluss „Fertig!“', hinweis: 'Die Bedingung `zahl <= 5` zählt bis einschließlich 5. „Fertig!“ gehört **hinter** die Schleife.' },
          { typ: 'code_regex', muster: '\\bfor\\s*\\(', ziel: 'Du benutzt eine `for`-Schleife' },
        ],
        tipps: ['`for (let zahl = 1; zahl <= 5; zahl++) {` zählt 1, 2, 3, 4, 5.', 'In der Schleife: `console.log(zahl);`', 'Nach der schließenden `}`: `console.log("Fertig!");`'],
        loesung: L('for (let zahl = 1; zahl <= 5; zahl++) {', '  console.log(zahl);', '}', 'console.log("Fertig!");'),
      },
    },
    {
      id: 'js-funktionen',
      kapitel: K3,
      titel: 'Funktionen – eigene Befehle',
      intro: 'Eine **Funktion** ist ein eigener kleiner Befehl, den du einmal schreibst und beliebig oft benutzt. Sie nimmt Werte entgegen und gibt ein Ergebnis zurück.',
      beispiel: {
        code: L('function begruessen(name) {', '  return "Hallo " + name + "!";', '}', '', 'const quadrat = (zahl) => zahl * zahl;', '', 'console.log(begruessen("Mia"));', 'console.log(quadrat(5));'),
        erklaerungen: [
          { z: [1, 3], text: '`function` erfindet einen neuen Befehl namens `begruessen`. Er bekommt einen Wert hinein, den **Parameter** `name`. `return` gibt das Ergebnis zurück – wie das Produkt, das aus einer Maschine herauskommt.' },
          { z: 5, text: 'Kurzschreibweise: eine **Pfeilfunktion** (`=>`). Bei nur einer Zeile steht das Ergebnis direkt hinter dem Pfeil – das `return` entfällt.' },
          { z: 7, text: 'So **rufst** du die Funktion auf: Der Wert „Mia“ landet im Parameter `name`. `console.log` zeigt das zurückgegebene Ergebnis an.' },
          { z: 8, text: 'Beim Aufruf `quadrat(5)` ist `zahl` gleich 5 – das Ergebnis ist 25.' },
        ],
      },
      aufgabe: {
        text: 'Schreibe eine Funktion `verdopple(zahl)`, die das Doppelte der Zahl **zurückgibt**. Rufe sie mit `21` auf und gib das Ergebnis mit `console.log` aus.',
        startcode: L('// Schreibe hier deine Funktion', '', ''),
        tests: [
          { typ: 'code_regex', muster: '(function\\s+verdopple\\s*\\(|(const|let|var)\\s+verdopple\\s*=)', ziel: 'Du hast die Funktion `verdopple` angelegt' },
          { typ: 'ausgabe_gleich', wert: '42', ziel: 'Dein Programm gibt `verdopple(21)` aus (also 42)' },
          { typ: 'aufruf', code: 'console.log(verdopple(4));', erwartet: '8', ziel: '`verdopple(4)` ergibt 8', hinweis: 'Die Funktion muss ihr Ergebnis mit `return` zurückgeben – nicht nur ausgeben.' },
          { typ: 'aufruf', code: 'console.log(verdopple(-3));', erwartet: '-6', ziel: '`verdopple(-3)` ergibt -6' },
        ],
        tipps: ['Beginne mit `function verdopple(zahl) {`.', 'Im Block: `return zahl * 2;` – dann `}`.', 'Danach: `console.log(verdopple(21));`'],
        loesung: L('function verdopple(zahl) {', '  return zahl * 2;', '}', '', 'console.log(verdopple(21));'),
      },
    },
    {
      id: 'js-arrays',
      kapitel: K4,
      titel: 'Arrays – viele Werte in einer Variable',
      intro: 'Oft hast du viele zusammengehörige Werte, z. B. alle Namen einer Klasse. Dafür gibt es **Arrays** (Listen).',
      beispiel: {
        code: L('const farben = ["rot", "grün", "blau"];', 'console.log(farben[0]);', 'farben.push("gelb");', 'console.log(farben.length);', 'for (const farbe of farben) {', '  console.log("Ich mag", farbe);', '}'),
        erklaerungen: [
          { z: 1, text: 'Ein **Array** steht in eckigen Klammern, die Elemente sind durch Kommas getrennt. (Trotz `const` darfst du Elemente hinzufügen – nur die Variable selbst kann nicht neu zugewiesen werden.)' },
          { z: 2, text: 'Mit `[0]` holst du ein Element. **Gezählt wird ab 0!** `farben[0]` ist „rot“, `farben[1]` wäre „grün“.' },
          { z: 3, text: '`push` hängt ein neues Element hinten an.' },
          { z: 4, text: '`length` ist die Anzahl der Elemente – jetzt sind es 4. (Ohne Klammern!)' },
          { z: [5, 7], text: '`for … of` geht das Array Element für Element durch: `farbe` ist bei jedem Durchgang das nächste Element.' },
        ],
      },
      aufgabe: {
        text: 'Lege ein Array `tiere` mit drei Tieren an. Hänge mit `push` ein viertes Tier an. Gib danach mit einer Schleife jedes Tier in der Form `Tier: Hund` aus.',
        startcode: L('// Deine Tierliste', ''),
        tests: [
          { typ: 'code_regex', muster: '\\btiere\\s*=\\s*\\[', ziel: 'Du hast ein Array `tiere` angelegt' },
          { typ: 'code_regex', muster: 'tiere\\.push\\(', ziel: 'Du fügst mit `push` ein Tier hinzu' },
          { typ: 'zeilen', min: 4, max: 4, ziel: 'Es werden genau 4 Zeilen ausgegeben', hinweis: 'Drei Tiere im Array plus eines mit `push` = vier Zeilen.' },
          { typ: 'ausgabe_regex', muster: '^(Tier: \\S.*(\\n|$)){4}$', ziel: 'Jede Zeile hat die Form `Tier: Name`', hinweis: '`console.log("Tier:", tier)` setzt das Leerzeichen automatisch.' },
          { typ: 'code_regex', muster: '\\bfor\\b|forEach', ziel: 'Du gehst das Array mit einer Schleife durch' },
        ],
        tipps: ['`const tiere = ["Hund", "Katze", "Maus"];`', '`tiere.push("Pferd");`', '`for (const tier of tiere) {` und darin `console.log("Tier:", tier);`'],
        loesung: L('const tiere = ["Hund", "Katze", "Maus"];', 'tiere.push("Pferd");', 'for (const tier of tiere) {', '  console.log("Tier:", tier);', '}'),
      },
    },
    {
      id: 'js-objekte',
      kapitel: K4,
      titel: 'Objekte – Eigenschaften und Werte',
      intro: 'Ein Array kennt seine Elemente nur über die Platznummer. Ein **Objekt** benennt jeden Wert mit einem Namen – wie ein Steckbrief.',
      beispiel: {
        code: L('const person = { name: "Mia", alter: 12 };', 'console.log(person.name);', 'person.stadt = "Köln";', 'for (const [schluessel, wert] of Object.entries(person)) {', '  console.log(schluessel, "=", wert);', '}'),
        erklaerungen: [
          { z: 1, text: 'Ein **Objekt** steht in geschweiften Klammern und besteht aus Paaren `eigenschaft: wert`. Hier ist `name` die Eigenschaft und `"Mia"` der Wert.' },
          { z: 2, text: 'Mit einem Punkt greifst du auf eine Eigenschaft zu: `person.name`.' },
          { z: 3, text: 'So fügst du eine neue Eigenschaft hinzu (oder überschreibst eine vorhandene).' },
          { z: [4, 6], text: '`Object.entries(person)` liefert alle Paare als Liste. Jedes Paar zerlegen wir direkt in `schluessel` und `wert`.' },
        ],
      },
      aufgabe: {
        text: 'Erstelle ein Objekt `auto` mit den Eigenschaften `marke`, `farbe` und `baujahr`. Gib mit einer Schleife jedes Paar in der Form `eigenschaft: wert` aus, zum Beispiel `marke: VW`.',
        startcode: L('// Dein Auto', ''),
        tests: [
          { typ: 'code_regex', muster: '(?=[\\s\\S]*\\bmarke\\b)(?=[\\s\\S]*\\bfarbe\\b)(?=[\\s\\S]*\\bbaujahr\\b)', ziel: 'Das Objekt hat die Eigenschaften `marke`, `farbe` und `baujahr`' },
          { typ: 'zeilen', min: 3, max: 3, ziel: 'Es werden genau 3 Zeilen ausgegeben' },
          { typ: 'ausgabe_regex', muster: '(?=[\\s\\S]*^marke: \\S)(?=[\\s\\S]*^farbe: \\S)(?=[\\s\\S]*^baujahr: \\S)', flags: 'm', ziel: 'Die Zeilen lauten `marke: …`, `farbe: …` und `baujahr: …`', hinweis: 'Setze die Zeile aus Eigenschaft und Wert zusammen, z. B. mit einem Template-String oder mit `schluessel + ": " + wert`.' },
          { typ: 'code_regex', muster: 'Object\\.(entries|keys)\\(|\\bfor\\s*\\(\\s*(const|let)\\s+\\w+\\s+in\\b', ziel: 'Du gehst die Eigenschaften mit einer Schleife durch (z. B. mit `Object.entries`)' },
        ],
        tipps: ['`const auto = { marke: "VW", farbe: "blau", baujahr: 2015 };`', '`for (const [schluessel, wert] of Object.entries(auto)) {`', 'Darin: `console.log(schluessel + ": " + wert);`'],
        loesung: L('const auto = { marke: "VW", farbe: "blau", baujahr: 2015 };', 'for (const [schluessel, wert] of Object.entries(auto)) {', '  console.log(`${schluessel}: ${wert}`);', '}'),
      },
    },
  ],
};
