export type Sprache = 'python' | 'javascript' | 'html' | 'rust';

interface TestBasis {
  /** Wird dem Lernenden als Ziel angezeigt, z. B. „Die letzte Zeile ist 42“. */
  ziel: string;
  /** Wird angezeigt, wenn das Ziel nicht erreicht wurde. */
  hinweis?: string;
}

/**
 * Automatische Prüfungen für eine Aufgabe. Es wird bewusst nicht der exakte Code
 * verglichen, sondern was das Programm ausgibt bzw. wie die Seite aussieht –
 * so gibt es immer mehrere richtige Lösungen.
 */
export type Test = TestBasis &
  (
    | { typ: 'ausgabe_gleich'; wert: string }
    | { typ: 'ausgabe_enthaelt'; wert: string }
    | { typ: 'ausgabe_regex'; muster: string; flags?: string }
    | { typ: 'zeilen'; min?: number; max?: number }
    | { typ: 'code_regex'; muster: string; flags?: string }
    /** Hängt `code` ans Programm an (Python/JS) und vergleicht nur die zusätzliche Ausgabe. */
    | { typ: 'aufruf'; code: string; erwartet: string }
    /**
     * Ändert den Code per Regex (z. B. andere Startwerte), führt jede Variante aus und
     * vergleicht die Ausgabe. So erkennt man Lösungen, die nur für einen Wert „geschummelt“ sind.
     */
    | { typ: 'variante'; ersetze: { muster: string; flags?: string }; faelle: { durch: string; erwartet: string }[] }
    | { typ: 'html_element'; selector: string; min?: number; text?: string }
    | { typ: 'html_attr'; selector: string; attr: string; wert?: string }
    | {
        typ: 'css';
        selector: string;
        eigenschaft: string;
        gleich?: string[];
        nicht?: string;
        farbe?: 'rot' | 'gruen' | 'blau';
        min?: number;
      }
  );

export interface Erklaerung {
  /** Zeilennummer (ab 1) oder Bereich [von, bis] im Beispielcode. */
  z: number | [number, number];
  text: string;
}

export interface Lektion {
  id: string;
  titel: string;
  kapitel: string;
  intro: string;
  beispiel: {
    code: string;
    erklaerungen: Erklaerung[];
  };
  aufgabe: {
    text: string;
    startcode: string;
    tests: Test[];
    tipps: string[];
    loesung: string;
  };
}

export interface Kurs {
  id: string;
  sprache: Sprache;
  name: string;
  kuerzel: string;
  beschreibung: string;
  farbe: string;
  /** Textfarbe auf der Kursfarbe (für gute Lesbarkeit). */
  textfarbe: string;
  /**
   * Wie viel Prozent der Kursfarbe in Schrift und Balken stecken (der Rest ist die normale Textfarbe).
   * Sehr helle Farben wie Gelb brauchen einen kleinen Wert, damit sie auf Weiß lesbar bleiben. Standard: 70.
   */
  akzentAnteil?: number;
  lektionen: Lektion[];
}

export interface RunResult {
  ok: boolean;
  stdout: string;
  /** Nicht-fatale Meldungen (z. B. console.error), werden gedämpft angezeigt. */
  stderr?: string;
  /** Fehlermeldung (bereinigt), falls ok === false. */
  fehler?: string;
  art?: 'syntax' | 'laufzeit' | 'compile' | 'timeout' | 'netz';
  /** Zeilennummer des Fehlers im Code des Lernenden, falls bekannt. */
  zeile?: number;
}

export type StatusFn = (text: string) => void;
