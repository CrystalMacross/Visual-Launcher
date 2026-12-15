import type { Kurs } from '../types';
import { L } from './helfer';

const K1 = 'Die ersten Schritte';
const K2 = 'Entscheidungen & Wiederholungen';
const K3 = 'Code ordnen';
const K4 = 'Daten sammeln';

export const python: Kurs = {
  id: 'python',
  sprache: 'python',
  name: 'Python',
  kuerzel: 'Py',
  beschreibung: 'Einsteigerfreundlich und fast wie Englisch zu lesen. Beliebt für Daten, KI, Automatisierung und Spiele.',
  farbe: '#3776ab',
  textfarbe: '#ffffff',
  akzentAnteil: 75,
  lektionen: [
    {
      id: 'py-ausgabe',
      kapitel: K1,
      titel: 'Text ausgeben mit print()',
      intro:
        'Ein Programm ist eine Liste von Anweisungen, die der Computer von oben nach unten abarbeitet. Die wichtigste erste Anweisung: etwas auf dem Bildschirm anzeigen. In Python macht das `print()`.',
      beispiel: {
        code: L('print("Hallo Welt!")', 'print("Ich lerne Python.")', 'print(2 + 3)'),
        erklaerungen: [
          { z: 1, text: '`print(...)` ist ein Befehl. Alles in den Klammern wird angezeigt. Text steht dabei immer in Anführungszeichen: `"Hallo Welt!"`.' },
          { z: 2, text: 'Jedes `print` beginnt eine neue Zeile in der Ausgabe.' },
          { z: 3, text: 'Ohne Anführungszeichen rechnet Python: `2 + 3` ergibt `5`. Gerechnet wird mit `+`, `-`, `*` (mal) und `/` (geteilt).' },
        ],
      },
      aufgabe: {
        text: 'Gib mit `print()` drei Zeilen aus: Zeile 1 dein Name, Zeile 2 dein Lieblingsessen (jeweils als Text) und Zeile 3 das Ergebnis von `6 * 7`.',
        startcode: L('# Schreibe hier deinen Code', ''),
        tests: [
          { typ: 'zeilen', min: 3, ziel: 'Das Programm gibt mindestens 3 Zeilen aus', hinweis: 'Du brauchst drei `print(...)`-Befehle – einen pro Zeile.' },
          { typ: 'ausgabe_regex', muster: '(^|\\n)42$', ziel: 'Die letzte Zeile ist das Ergebnis von `6 * 7` (also 42)', hinweis: 'Schreibe `print(6 * 7)` – ohne Anführungszeichen, damit Python rechnet.' },
          { typ: 'code_regex', muster: '6\\s*\\*\\s*7', ziel: 'Du lässt Python `6 * 7` selbst rechnen', hinweis: 'Rechne nicht im Kopf – schreibe `6 * 7` in dein `print`.' },
        ],
        tipps: ['Text braucht Anführungszeichen: `print("Mia")`. Zahlen und Rechnungen nicht.', 'Drei Zeilen Ausgabe heißt: drei `print`-Befehle untereinander.', 'Die letzte Zeile lautet `print(6 * 7)`.'],
        loesung: L('print("Mia")', 'print("Pizza")', 'print(6 * 7)'),
      },
    },
    {
      id: 'py-variablen',
      kapitel: K1,
      titel: 'Variablen – Werte merken',
      intro: 'Eine Variable ist wie eine beschriftete Schachtel: Du legst einen Wert hinein und kannst ihn später über den Namen wieder herausholen.',
      beispiel: {
        code: L('name = "Mia"', 'alter = 12', 'print(name)', 'print("Ich bin", alter, "Jahre alt")', 'alter = alter + 1', 'print("Nächstes Jahr:", alter)'),
        erklaerungen: [
          { z: 1, text: '`name = "Mia"` legt eine Variable namens `name` an und speichert den Text „Mia“ darin. Das `=` heißt hier **speichern**, nicht „ist gleich“.' },
          { z: 2, text: 'Auch Zahlen kann man speichern – ohne Anführungszeichen.' },
          { z: 3, text: '`print(name)` zeigt den **Inhalt** der Variable („Mia“), nicht das Wort `name`.' },
          { z: 4, text: '`print` kann mehrere Dinge auf einmal zeigen, getrennt durch Kommas. Python setzt automatisch ein Leerzeichen dazwischen.' },
          { z: 5, text: 'Erst wird rechts gerechnet (`12 + 1`), dann kommt das Ergebnis zurück in `alter`. So verändert man eine Variable.' },
          { z: 6, text: 'Jetzt steht die 13 in `alter`.' },
        ],
      },
      aufgabe: {
        text: 'Lege eine Variable `stadt` mit dem Namen deiner Stadt an und eine Variable `punkte` mit dem Wert `10`. Erhöhe `punkte` um 5 und gib dann beide in einer Zeile aus: erst `stadt`, dann `punkte`.',
        startcode: L('# Lege hier deine Variablen an', ''),
        tests: [
          { typ: 'code_regex', muster: '\\bstadt\\s*=', ziel: 'Du hast die Variable `stadt` angelegt' },
          { typ: 'code_regex', muster: '\\bpunkte\\s*=\\s*10\\b', ziel: 'Du hast `punkte` mit dem Wert 10 angelegt' },
          { typ: 'code_regex', muster: 'punkte\\s*(\\+=\\s*5|=\\s*punkte\\s*\\+\\s*5)', ziel: 'Du erhöhst `punkte` um 5', hinweis: 'Zum Beispiel: `punkte = punkte + 5`' },
          { typ: 'ausgabe_regex', muster: '^\\S.* 15$', ziel: 'Es erscheint eine Zeile mit der Stadt und danach der Zahl 15', hinweis: '`print(stadt, punkte)` zeigt beide Werte in einer Zeile.' },
        ],
        tipps: ['Text braucht Anführungszeichen, Zahlen nicht: `stadt = "Berlin"`, `punkte = 10`.', 'Zum Erhöhen: `punkte = punkte + 5`.', 'Gib beide Variablen zusammen aus: `print(stadt, punkte)`.'],
        loesung: L('stadt = "Berlin"', 'punkte = 10', 'punkte = punkte + 5', 'print(stadt, punkte)'),
      },
    },
    {
      id: 'py-datentypen',
      kapitel: K1,
      titel: 'Zahlen, Text und Rechnen',
      intro: 'Python unterscheidet, ob ein Wert eine Zahl oder ein Text ist – das nennt man den **Datentyp**. Damit ändert sich, was du mit dem Wert tun kannst.',
      beispiel: {
        code: L(
          'preis = 4.5',
          'anzahl = 3',
          'gesamt = preis * anzahl',
          'print(gesamt)',
          'vorname = "Ada"',
          'print("Hallo " + vorname)',
          'print(f"{anzahl} Stück kosten {gesamt} Euro")',
          'print(type(preis))',
        ),
        erklaerungen: [
          { z: [1, 2], text: 'Zahlen gibt es in zwei Sorten: ganze Zahlen (`int`, z. B. `3`) und Kommazahlen (`float`, z. B. `4.5`). Das Komma schreibt man in Python als **Punkt**.' },
          { z: 3, text: 'Mit Variablen kann man rechnen. `*` bedeutet mal. Das Ergebnis (13.5) wird in `gesamt` gespeichert.' },
          { z: 4, text: 'Zeigt `13.5` an.' },
          { z: 5, text: 'Text heißt in Python `str` (von „string“, Zeichenkette).' },
          { z: 6, text: 'Mit `+` kann man Texte aneinanderhängen. Achte auf das Leerzeichen nach „Hallo“.' },
          { z: 7, text: 'Ein **f-String** (ein `f` vor den Anführungszeichen) setzt Variablen direkt in den Text ein: Alles in `{…}` wird durch den Wert ersetzt.' },
          { z: 8, text: '`type()` verrät, welche Sorte ein Wert ist – hier `float`.' },
        ],
      },
      aufgabe: {
        text: 'Ein Kinoticket kostet 8 Euro, es kommen 4 Personen. Lege `ticket` und `personen` an, berechne `gesamt` und gib mit einem f-String genau diesen Satz aus: `4 Tickets kosten 32 Euro`.',
        startcode: L('# Kinotickets', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: '4 Tickets kosten 32 Euro', ziel: 'Die Ausgabe lautet genau: `4 Tickets kosten 32 Euro`', hinweis: 'So geht es: `print(f"{personen} Tickets kosten {gesamt} Euro")`' },
          { typ: 'code_regex', muster: '\\bf["\']', ziel: 'Du benutzt einen f-String', hinweis: 'Vor den Anführungszeichen steht ein `f`.' },
          { typ: 'code_regex', muster: '\\bticket\\s*\\*\\s*personen|\\bpersonen\\s*\\*\\s*ticket', ziel: 'Python berechnet `gesamt` aus den Variablen `ticket` und `personen`', hinweis: 'Schreibe `gesamt = ticket * personen`.' },
        ],
        tipps: ['Lege zuerst die zwei Variablen an: `ticket = 8` und `personen = 4`.', '`gesamt = ticket * personen`', 'Im f-String stehen die Variablen in geschweiften Klammern: `{personen}` und `{gesamt}`.'],
        loesung: L('ticket = 8', 'personen = 4', 'gesamt = ticket * personen', 'print(f"{personen} Tickets kosten {gesamt} Euro")'),
      },
    },
    {
      id: 'py-bedingungen',
      kapitel: K2,
      titel: 'Entscheidungen mit if',
      intro:
        'Programme müssen Entscheidungen treffen. Dazu vergleichst du Werte: `>` größer, `<` kleiner, `>=` größer oder gleich, `==` ist gleich (zwei Gleichheitszeichen!), `!=` ist nicht gleich.',
      beispiel: {
        code: L('temperatur = 25', '', 'if temperatur > 30:', '    print("Heiß!")', 'elif temperatur > 18:', '    print("Angenehm")', 'else:', '    print("Kühl")'),
        erklaerungen: [
          { z: 1, text: 'Wir merken uns eine Temperatur.' },
          { z: 3, text: '`if` heißt „falls“. Python prüft die Bedingung `temperatur > 30`. Am Zeilenende steht ein **Doppelpunkt**.' },
          { z: 4, text: 'Die **Einrückung** (4 Leerzeichen) zeigt, was zum `if` gehört. Es passiert nur, wenn die Bedingung stimmt.' },
          { z: [5, 6], text: '`elif` („sonst falls“) prüft eine zweite Bedingung, wenn die erste nicht gestimmt hat. 25 ist größer als 18 – also erscheint „Angenehm“.' },
          { z: [7, 8], text: '`else` („sonst“) gilt, wenn keine der Bedingungen zugetroffen hat.' },
        ],
      },
      aufgabe: {
        text: 'Die Variable `alter` ist vorgegeben. Gib `Kind` aus, wenn `alter` kleiner als 13 ist, `Teenager`, wenn `alter` kleiner als 20 ist, und sonst `Erwachsen`.',
        startcode: L('alter = 15', '', '# Schreibe hier dein if / elif / else', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: 'Teenager', ziel: 'Bei `alter = 15` erscheint „Teenager“' },
          { typ: 'variante', ersetze: { muster: '^alter\\s*=.*$', flags: 'm' }, faelle: [{ durch: 'alter = 8', erwartet: 'Kind' }], ziel: 'Bei `alter = 8` erscheint „Kind“', hinweis: 'Prüfe die Grenzen: `<` und `<=` machen einen Unterschied.' },
          { typ: 'variante', ersetze: { muster: '^alter\\s*=.*$', flags: 'm' }, faelle: [{ durch: 'alter = 30', erwartet: 'Erwachsen' }], ziel: 'Bei `alter = 30` erscheint „Erwachsen“', hinweis: 'Der `else`-Zweig gilt für alles, was nicht vorher zutraf.' },
          { typ: 'code_regex', muster: '\\bif\\b', ziel: 'Du benutzt `if`' },
        ],
        tipps: ['Beginne mit `if alter < 13:` und rücke die nächste Zeile ein.', 'Für die mittlere Gruppe brauchst du `elif alter < 20:`.', 'Alles andere fängt `else:` auf. Vergiss die Doppelpunkte nicht!'],
        loesung: L('alter = 15', '', 'if alter < 13:', '    print("Kind")', 'elif alter < 20:', '    print("Teenager")', 'else:', '    print("Erwachsen")'),
      },
    },
    {
      id: 'py-schleifen',
      kapitel: K2,
      titel: 'Schleifen – Dinge wiederholen',
      intro: 'Computer sind gut darin, Dinge immer wieder zu tun. Mit einer **Schleife** schreibst du den Code nur einmal und lässt ihn beliebig oft laufen.',
      beispiel: {
        code: L('for i in range(1, 4):', '    print("Runde", i)', '', 'zaehler = 3', 'while zaehler > 0:', '    print(zaehler)', '    zaehler = zaehler - 1', 'print("Start!")'),
        erklaerungen: [
          { z: 1, text: 'Eine `for`-Schleife wiederholt Code. `range(1, 4)` liefert die Zahlen 1, 2 und 3 – die **Endzahl 4 zählt nicht mehr mit**. Bei jedem Durchgang steckt die aktuelle Zahl in `i`.' },
          { z: 2, text: 'Eingerückt heißt: wird bei jedem Durchgang wiederholt.' },
          { z: 4, text: 'Wir starten bei 3.' },
          { z: [5, 7], text: 'Eine `while`-Schleife läuft, **solange** die Bedingung stimmt. Mit `zaehler = zaehler - 1` zählen wir runter – sonst würde sie nie enden (eine **Endlosschleife**!).' },
          { z: 8, text: 'Diese Zeile ist nicht eingerückt: Sie läuft erst, wenn die Schleife fertig ist.' },
        ],
      },
      aufgabe: {
        text: 'Gib mit einer `for`-Schleife die Zahlen von 1 bis 5 aus, jede in einer eigenen Zeile. Danach soll in einer letzten Zeile `Fertig!` stehen.',
        startcode: L('# Zähle von 1 bis 5', ''),
        tests: [
          { typ: 'ausgabe_gleich', wert: '1\n2\n3\n4\n5\nFertig!', ziel: 'Ausgabe: 1, 2, 3, 4, 5 – jeweils in einer Zeile – und zum Schluss „Fertig!“', hinweis: '`range(1, 6)` zählt von 1 bis 5. „Fertig!“ gehört **nach** der Schleife (nicht eingerückt).' },
          { typ: 'code_regex', muster: '\\bfor\\s+\\w+\\s+in\\b', ziel: 'Du benutzt eine `for`-Schleife' },
        ],
        tipps: ['`for zahl in range(1, 6):` zählt 1, 2, 3, 4, 5.', 'In der Schleife (eingerückt): `print(zahl)`.', 'Nach der Schleife, ohne Einrückung: `print("Fertig!")`.'],
        loesung: L('for zahl in range(1, 6):', '    print(zahl)', 'print("Fertig!")'),
      },
    },
    {
      id: 'py-funktionen',
      kapitel: K3,
      titel: 'Funktionen – eigene Befehle',
      intro: 'Eine **Funktion** ist ein eigener kleiner Befehl, den du einmal schreibst und beliebig oft benutzt. Sie nimmt Werte entgegen und gibt ein Ergebnis zurück.',
      beispiel: {
        code: L('def begruessen(name):', '    return "Hallo " + name + "!"', '', 'def quadrat(zahl):', '    return zahl * zahl', '', 'print(begruessen("Mia"))', 'print(quadrat(5))'),
        erklaerungen: [
          { z: 1, text: '`def` erfindet einen neuen Befehl. Er heißt `begruessen` und bekommt einen Wert hinein: den **Parameter** `name`.' },
          { z: 2, text: '`return` gibt das Ergebnis zurück – wie das Produkt, das aus einer Maschine herauskommt. Der Block ist eingerückt.' },
          { z: [4, 5], text: 'Dasselbe mit Zahlen: `quadrat` gibt `zahl * zahl` zurück.' },
          { z: 7, text: 'So **rufst** du die Funktion auf: Der Wert „Mia“ landet im Parameter `name`. `print` zeigt das zurückgegebene Ergebnis an.' },
          { z: 8, text: 'Beim Aufruf `quadrat(5)` ist `zahl` gleich 5 – das Ergebnis ist 25.' },
        ],
      },
      aufgabe: {
        text: 'Schreibe eine Funktion `verdopple(zahl)`, die das Doppelte der Zahl **zurückgibt**. Rufe sie mit `21` auf und gib das Ergebnis mit `print` aus.',
        startcode: L('# Schreibe hier deine Funktion', '', ''),
        tests: [
          { typ: 'code_regex', muster: 'def\\s+verdopple\\s*\\(', ziel: 'Du hast die Funktion `verdopple` mit `def` angelegt' },
          { typ: 'ausgabe_gleich', wert: '42', ziel: 'Dein Programm gibt `verdopple(21)` aus (also 42)' },
          { typ: 'aufruf', code: 'print(verdopple(4))', erwartet: '8', ziel: '`verdopple(4)` ergibt 8', hinweis: 'Die Funktion muss ihr Ergebnis mit `return` zurückgeben – nicht nur ausgeben.' },
          { typ: 'aufruf', code: 'print(verdopple(-3))', erwartet: '-6', ziel: '`verdopple(-3)` ergibt -6' },
        ],
        tipps: ['Beginne mit `def verdopple(zahl):` und rücke die nächste Zeile ein.', 'Im Block: `return zahl * 2`.', 'Ganz unten, nicht eingerückt: `print(verdopple(21))`.'],
        loesung: L('def verdopple(zahl):', '    return zahl * 2', '', 'print(verdopple(21))'),
      },
    },
    {
      id: 'py-listen',
      kapitel: K4,
      titel: 'Listen – viele Werte in einer Variable',
      intro: 'Oft hast du viele zusammengehörige Werte, z. B. alle Namen einer Klasse. Dafür gibt es **Listen**.',
      beispiel: {
        code: L('farben = ["rot", "grün", "blau"]', 'print(farben[0])', 'farben.append("gelb")', 'print(len(farben))', 'for farbe in farben:', '    print("Ich mag", farbe)'),
        erklaerungen: [
          { z: 1, text: 'Eine **Liste** steht in eckigen Klammern, die Elemente sind durch Kommas getrennt.' },
          { z: 2, text: 'Mit `[0]` holst du ein Element. **Gezählt wird ab 0!** `farben[0]` ist „rot“, `farben[1]` wäre „grün“.' },
          { z: 3, text: '`append` hängt ein neues Element hinten an die Liste.' },
          { z: 4, text: '`len()` zählt die Elemente – jetzt sind es 4.' },
          { z: [5, 6], text: 'Eine `for`-Schleife kann auch eine Liste durchlaufen: `farbe` ist bei jedem Durchgang das nächste Element.' },
        ],
      },
      aufgabe: {
        text: 'Lege eine Liste `tiere` mit drei Tieren an. Hänge mit `append` ein viertes Tier an. Gib danach mit einer Schleife jedes Tier in der Form `Tier: Hund` aus.',
        startcode: L('# Deine Tierliste', ''),
        tests: [
          { typ: 'code_regex', muster: '\\btiere\\s*=\\s*\\[', ziel: 'Du hast eine Liste `tiere` angelegt' },
          { typ: 'code_regex', muster: 'tiere\\.append\\(', ziel: 'Du fügst mit `append` ein Tier hinzu' },
          { typ: 'zeilen', min: 4, max: 4, ziel: 'Es werden genau 4 Zeilen ausgegeben', hinweis: 'Drei Tiere in der Liste plus eines mit `append` = vier Zeilen.' },
          { typ: 'ausgabe_regex', muster: '^(Tier: \\S.*(\\n|$)){4}$', ziel: 'Jede Zeile hat die Form `Tier: Name`', hinweis: '`print("Tier:", tier)` setzt das Leerzeichen automatisch.' },
          { typ: 'code_regex', muster: 'for\\s+\\w+\\s+in\\s+tiere', ziel: 'Du gehst die Liste mit einer `for`-Schleife durch' },
        ],
        tipps: ['`tiere = ["Hund", "Katze", "Maus"]`', '`tiere.append("Pferd")`', '`for tier in tiere:` und darin `print("Tier:", tier)`.'],
        loesung: L('tiere = ["Hund", "Katze", "Maus"]', 'tiere.append("Pferd")', 'for tier in tiere:', '    print("Tier:", tier)'),
      },
    },
    {
      id: 'py-dictionaries',
      kapitel: K4,
      titel: 'Dictionaries – Schlüssel und Werte',
      intro: 'Eine Liste kennt ihre Elemente nur über die Platznummer. Ein **Dictionary** (Wörterbuch) benennt jeden Wert mit einem **Schlüssel** – wie ein Steckbrief.',
      beispiel: {
        code: L('person = {"name": "Mia", "alter": 12}', 'print(person["name"])', 'person["stadt"] = "Köln"', 'for schluessel, wert in person.items():', '    print(schluessel, "=", wert)'),
        erklaerungen: [
          { z: 1, text: 'Ein **Dictionary** steht in geschweiften Klammern und besteht aus Paaren `schluessel: wert`. Hier ist `"name"` der Schlüssel und `"Mia"` der Wert.' },
          { z: 2, text: 'Mit dem Schlüssel in eckigen Klammern holst du den Wert.' },
          { z: 3, text: 'So fügst du ein neues Paar hinzu (oder überschreibst ein vorhandenes).' },
          { z: [4, 5], text: '`.items()` liefert alle Paare. In der Schleife stehen Schlüssel und Wert in zwei Variablen.' },
        ],
      },
      aufgabe: {
        text: 'Erstelle ein Dictionary `auto` mit den Schlüsseln `marke`, `farbe` und `baujahr`. Gib mit einer Schleife jedes Paar in der Form `schluessel: wert` aus, zum Beispiel `marke: VW`.',
        startcode: L('# Dein Auto', ''),
        tests: [
          { typ: 'code_regex', muster: '(?=[\\s\\S]*["\']marke["\'])(?=[\\s\\S]*["\']farbe["\'])(?=[\\s\\S]*["\']baujahr["\'])', ziel: 'Das Dictionary hat die Schlüssel `marke`, `farbe` und `baujahr`', hinweis: 'Schlüssel stehen in Anführungszeichen: `"marke": "VW"`.' },
          { typ: 'zeilen', min: 3, max: 3, ziel: 'Es werden genau 3 Zeilen ausgegeben' },
          { typ: 'ausgabe_regex', muster: '(?=[\\s\\S]*^marke: \\S)(?=[\\s\\S]*^farbe: \\S)(?=[\\s\\S]*^baujahr: \\S)', flags: 'm', ziel: 'Die Zeilen lauten `marke: …`, `farbe: …` und `baujahr: …`', hinweis: 'Mit einem f-String: `print(f"{schluessel}: {wert}")`.' },
          { typ: 'code_regex', muster: '\\.items\\(\\)', ziel: 'Du benutzt `.items()` in einer Schleife' },
        ],
        tipps: ['`auto = {"marke": "VW", "farbe": "blau", "baujahr": 2015}`', '`for schluessel, wert in auto.items():`', 'Darin: `print(f"{schluessel}: {wert}")`.'],
        loesung: L('auto = {"marke": "VW", "farbe": "blau", "baujahr": 2015}', 'for schluessel, wert in auto.items():', '    print(f"{schluessel}: {wert}")'),
      },
    },
  ],
};
