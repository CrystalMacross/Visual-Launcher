import type { CSSProperties } from 'react';
import type { Kurs } from '../types';

/** Setzt die Kursfarben als CSS-Variablen (werden in styles.css benutzt). */
export function kursStil(k: Kurs): CSSProperties {
  return {
    '--akzent': k.farbe,
    '--akzent-text': k.textfarbe,
    '--akzent-anteil': `${k.akzentAnteil ?? 70}%`,
  } as CSSProperties;
}
