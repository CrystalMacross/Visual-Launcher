import type { Test } from '../types';
import type { Ergebnis } from '../checker/check';
import { Rich } from './Rich';

/** Checkliste der Aufgabenziele – wird nach „Prüfen“ mit ✓ und ✗ gefüllt. */
export function Ziele({ tests, ergebnisse }: { tests: Test[]; ergebnisse: Ergebnis[] | null }) {
  return (
    <ul className="ziele" data-testid="ziele">
      {tests.map((t, i) => {
        const e = ergebnisse?.[i];
        const zustand = !e ? 'offen' : e.ok ? 'ok' : 'fehl';
        return (
          <li key={i} className={`ziel ${zustand}`} data-zustand={zustand}>
            <span className="ziel-marke" aria-hidden="true">
              {zustand === 'ok' ? '✓' : zustand === 'fehl' ? '✗' : '○'}
            </span>
            <div>
              <Rich text={t.ziel} />
              {e && !e.ok && e.hinweis && (
                <p className="hinweis">
                  <Rich text={e.hinweis} />
                </p>
              )}
            </div>
          </li>
        );
      })}
    </ul>
  );
}
