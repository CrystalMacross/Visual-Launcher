import type { RunResult, Sprache } from '../types';
import { erklaereFehler } from '../checker/errors';

interface Props {
  sprache: Sprache;
  status: string | null;
  lauf: RunResult | null;
  leerText?: string;
  testid?: string;
}

const TITEL: Record<NonNullable<RunResult['art']>, string> = {
  syntax: 'Die Schreibweise stimmt noch nicht',
  compile: 'Der Compiler hat einen Fehler gefunden',
  laufzeit: 'Beim Ausführen ist etwas schiefgelaufen',
  timeout: 'Das Programm läuft zu lange',
  netz: 'Keine Verbindung',
};

/** Zeigt die Ausgabe eines Programms – oder eine verständlich erklärte Fehlermeldung. */
export function Ausgabe({ sprache, status, lauf, leerText = 'Hier erscheint die Ausgabe deines Programms.', testid }: Props) {
  if (status) {
    return (
      <div className="ausgabe laedt" role="status" data-testid={testid}>
        <span className="spinner" aria-hidden="true" /> {status}
      </div>
    );
  }
  if (!lauf) return <div className="ausgabe leer" data-testid={testid}>{leerText}</div>;

  const erklaerung = lauf.fehler ? erklaereFehler(sprache, lauf.fehler) : null;
  return (
    <div className="ausgabe" data-testid={testid} data-ok={lauf.ok}>
      {lauf.stdout !== '' && <pre className="aus-text">{lauf.stdout}</pre>}
      {lauf.ok && lauf.stdout === '' && <p className="leer">Das Programm ist fertig – es hat aber nichts ausgegeben.</p>}
      {lauf.stderr && <pre className="aus-warn">{lauf.stderr}</pre>}
      {!lauf.ok && (
        <div className="fehler" role="alert">
          <strong>
            {TITEL[lauf.art ?? 'laufzeit']}
            {lauf.zeile ? ` (Zeile ${lauf.zeile})` : ''}
          </strong>
          {erklaerung && <p className="erklaerung">💡 {erklaerung.replace(/`/g, '')}</p>}
          {lauf.fehler && <pre className="fehler-text">{lauf.fehler}</pre>}
        </div>
      )}
    </div>
  );
}
