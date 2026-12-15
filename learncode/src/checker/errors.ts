import type { Sprache } from '../types';

/** Übersetzt typische Fehlermeldungen in eine kurze, verständliche Erklärung auf Deutsch. */
export function erklaereFehler(sprache: Sprache, text: string): string | null {
  switch (sprache) {
    case 'python':
      return python(text);
    case 'javascript':
      return javascript(text);
    case 'rust':
      return rust(text);
    default:
      return null;
  }
}

function python(t: string): string | null {
  let m: RegExpMatchArray | null;
  if ((m = t.match(/NameError: name '(.+)' is not defined/)))
    return `Python kennt den Namen „${m[1]}“ nicht. Hast du dich vertippt (Groß-/Kleinschreibung zählt!) oder die Variable noch nicht angelegt? Bei Text fehlen vielleicht die Anführungszeichen.`;
  if (/IndentationError: expected an indented block/.test(t))
    return 'Nach einer Zeile mit Doppelpunkt (if, for, while, def …) muss die nächste Zeile eingerückt sein – am besten mit 4 Leerzeichen.';
  if (/IndentationError|TabError/.test(t))
    return 'Die Einrückung stimmt nicht. Alle Zeilen eines Blocks müssen gleich weit eingerückt sein (4 Leerzeichen).';
  if (/unterminated string literal|unterminated triple-quoted/.test(t))
    return 'Ein Text hat kein schließendes Anführungszeichen. Jedes öffnende „"“ braucht ein passendes schließendes.';
  if (/expected ':'/.test(t)) return 'Am Ende von if, elif, else, for, while und def fehlt ein Doppelpunkt (:).';
  if (/was never closed|unmatched '\)'|unexpected EOF/.test(t)) return 'Eine Klammer wurde nicht geschlossen (oder zu viel geschlossen). Zähle die öffnenden und schließenden Klammern.';
  if (/invalid syntax|SyntaxError/.test(t))
    return 'Die Schreibweise stimmt nicht. Prüfe Klammern, Anführungszeichen, Kommas und Doppelpunkte in der angezeigten Zeile (und der Zeile davor).';
  if (/can only concatenate str/.test(t))
    return 'Du willst Text und Zahl mit + verbinden. Nimm stattdessen einen f-String (f"… {zahl} …") oder wandle die Zahl mit str(zahl) um.';
  if (/unsupported operand type/.test(t)) return 'Diese beiden Werte lassen sich nicht so verrechnen – zum Beispiel Text und Zahl. Prüfe die Typen.';
  if (/ZeroDivisionError/.test(t)) return 'Durch 0 kann man nicht teilen.';
  if (/IndexError/.test(t)) return 'Du greifst auf einen Platz zu, den es nicht gibt. Denk daran: Gezählt wird ab 0, das letzte Element hat den Index len(liste) - 1.';
  if ((m = t.match(/KeyError: (.+)/))) return `Der Schlüssel ${m[1]} steht nicht im Dictionary. Prüfe die Schreibweise.`;
  if (/takes \d+ positional arguments? but \d+ (were|was) given/.test(t) || /missing \d+ required positional argument/.test(t))
    return 'Du übergibst der Funktion eine falsche Anzahl an Werten. Vergleiche den Aufruf mit den Parametern hinter def.';
  if ((m = t.match(/AttributeError: .* has no attribute '(.+)'/)))
    return `Dieses Objekt hat keine Eigenschaft oder Methode „${m[1]}“. Vertippt?`;
  if (/EOFError/.test(t)) return 'input() wird in LearnCode noch nicht unterstützt – arbeite mit festen Werten in Variablen.';
  if (/ValueError/.test(t)) return 'Der Wert hat die richtige Art, aber einen unpassenden Inhalt – zum Beispiel „abc“ in eine Zahl umwandeln.';
  if (/TypeError/.test(t)) return 'Ein Wert hat nicht den passenden Typ für diese Aktion (z. B. Text statt Zahl).';
  return null;
}

function javascript(t: string): string | null {
  let m: RegExpMatchArray | null;
  if ((m = t.match(/ReferenceError: (\w+) is not defined/)))
    return `JavaScript kennt „${m[1]}“ nicht. Vertippt (Groß-/Kleinschreibung zählt!), nicht mit let/const angelegt – oder bei Text die Anführungszeichen vergessen?`;
  if (/Assignment to constant variable/.test(t)) return 'Eine mit const angelegte Variable lässt sich nicht ändern. Lege sie mit let an, wenn sie sich ändern soll.';
  if ((m = t.match(/Identifier '(.+)' has already been declared/))) return `„${m[1]}“ wurde mit let/const schon einmal angelegt. Jede Variable legst du nur einmal an – danach änderst du sie nur noch.`;
  if (/Cannot access '.+' before initialization/.test(t)) return 'Du benutzt die Variable, bevor sie angelegt wurde. Lege sie weiter oben an.';
  if (/is not a function/.test(t)) return 'Du versuchst, etwas wie eine Funktion aufzurufen, das keine ist. Vertippt, oder fehlt ein Punkt/Name davor?';
  if (/Cannot read properties of (undefined|null)/.test(t)) return 'Du greifst auf eine Eigenschaft von „nichts“ (undefined/null) zu. Existiert die Variable oder der Eintrag wirklich?';
  if (/missing \) after argument list/.test(t)) return 'In einem Funktionsaufruf fehlt eine schließende Klammer oder ein Komma zwischen den Werten.';
  if (/Invalid or unexpected token|Unexpected string|Unexpected identifier|Unexpected token|Unexpected end of input|SyntaxError/.test(t))
    return 'Die Schreibweise stimmt nicht. Prüfe Klammern ( ) { }, Anführungszeichen, Kommas und Semikolons.';
  if (/RangeError/.test(t)) return 'Ein Wert liegt außerhalb des erlaubten Bereichs – oder eine Funktion ruft sich endlos selbst auf.';
  return null;
}

const RUST_CODES: Record<string, string> = {
  E0384: 'Du willst eine Variable ändern, die nicht veränderbar ist. In Rust sind Variablen standardmäßig unveränderlich – schreibe `let mut …`, wenn sie sich ändern soll.',
  E0596: 'Du willst etwas ändern, das nicht als `mut` angelegt oder geliehen wurde. Ergänze `mut` (bei der Variable) bzw. `&mut` (beim Leihen).',
  E0382: 'Der Wert wurde schon an jemand anderen weitergegeben („verschoben“) und gehört dir nicht mehr. Leihe ihn stattdessen mit `&` aus oder kopiere ihn mit `.clone()`.',
  E0499: 'Du hast denselben Wert zweimal gleichzeitig veränderbar (`&mut`) geliehen. Es darf immer nur eine schreibende Leihgabe geben.',
  E0502: 'Du leihst einen Wert gleichzeitig lesend und schreibend aus. Beende erst die eine Leihgabe, bevor die andere beginnt.',
  E0308: 'Der Typ passt nicht: Rust erwartet etwas anderes (z. B. `i32` statt Text). Prüfe, ob du ein Semikolon zu viel gesetzt hast oder Typen umwandeln musst (`as f64`).',
  E0425: 'Rust kennt diesen Namen nicht. Vertippt, nicht angelegt, oder die Funktion fehlt noch?',
  E0599: 'Für diesen Typ gibt es keine solche Methode oder Funktion. Vertippt – oder meinst du einen anderen Typ?',
  E0061: 'Die Funktion bekommt eine falsche Anzahl an Werten. Vergleiche den Aufruf mit der Funktionsdefinition.',
  E0004: 'Dein `match` deckt nicht alle Möglichkeiten ab. Ergänze einen letzten Zweig mit `_ => …`, der alles andere auffängt.',
  E0277: 'Dieser Typ kann das nicht. Häufig: Ein Wert lässt sich nicht mit `{}` ausgeben oder zwei verschiedene Zahlentypen werden verrechnet (`i32` und `f64` mit `as` angleichen).',
  E0106: 'Bei Referenzen im Rückgabewert braucht Rust eine Lebensdauer-Angabe. Gib stattdessen einen eigenen Wert (z. B. `String`) zurück.',
  E0369: 'Diese Rechenart ist für diesen Typ nicht erlaubt. Prüfe, ob du Zahlen mit Text mischst.',
  E0423: 'Hier wird ein Name als etwas benutzt, was er nicht ist (z. B. ein Struct wie eine Funktion). Prüfe die Schreibweise.',
  E0433: 'Ein Name oder Modul wurde nicht gefunden. Vertippt oder fehlt ein `use`?',
  E0432: 'Der Import (`use …`) passt nicht. Prüfe die Schreibweise.',
  E0560: 'Dieses Struct hat kein Feld mit diesem Namen. Vergleiche mit der `struct`-Definition.',
  E0063: 'Beim Erzeugen des Structs fehlt mindestens ein Feld. Alle Felder müssen angegeben werden.',
  E0609: 'Dieses Struct hat kein Feld mit diesem Namen. Vertippt?',
  E0614: 'Das `*` passt hier nicht – der Wert ist keine Referenz.',
  E0507: 'Du willst etwas aus einer Leihgabe herausnehmen, das dir nicht gehört. Nutze `.clone()` oder arbeite mit der Referenz weiter.',
  E0381: 'Die Variable wird benutzt, bevor sie einen Wert bekommen hat.',
  E0282: 'Rust kann den Typ nicht erraten. Schreibe ihn dazu, z. B. `let x: i32 = …`.',
};

function rust(t: string): string | null {
  if (/panicked at/.test(t)) {
    if (/divide by zero/.test(t)) return 'Das Programm ist abgestürzt (panic): Division durch 0.';
    if (/index out of bounds/.test(t)) return 'Das Programm ist abgestürzt (panic): Du greifst auf einen Platz außerhalb der Liste zu. Gezählt wird ab 0.';
    if (/overflow/.test(t)) return 'Das Programm ist abgestürzt (panic): Die Zahl ist zu groß für ihren Typ (Überlauf).';
    return 'Das Programm ist beim Ausführen abgestürzt (panic). Die Meldung darunter verrät, wo und warum.';
  }
  const codes = [...t.matchAll(/error\[(E\d{4})\]/g)].map((m) => m[1]);
  for (const c of codes) if (RUST_CODES[c]) return RUST_CODES[c];
  if (/expected `;`|expected one of .*`;`/.test(t)) return 'Es fehlt ein Semikolon `;` am Ende einer Anweisung (in der Zeile davor).';
  if (/unclosed delimiter|mismatched closing delimiter/.test(t)) return 'Eine Klammer { } ( ) oder [ ] wurde nicht geschlossen. Zähle öffnende und schließende Klammern.';
  if (/unterminated double quote string/.test(t)) return 'Ein Text hat kein schließendes Anführungszeichen.';
  if (/cannot find macro/.test(t)) return 'Dieses Makro gibt es nicht – bei `println!` darf das Ausrufezeichen nicht fehlen.';
  if (/error/.test(t)) return 'Der Compiler hat ein Problem gefunden. Lies die erste Fehlermeldung ganz oben – sie zeigt mit `-->` die Zeile und erklärt oft schon die Lösung.';
  return null;
}
