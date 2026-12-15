import type { Kurs } from '../types';
import { python } from './python';
import { javascript } from './javascript';
import { html } from './html';
import { rust } from './rust';

/** Alle Kurse in der Reihenfolge, in der sie auf der Startseite erscheinen. Neue Sprache = neue Datei + hier eintragen. */
export const kurse: Kurs[] = [python, javascript, html, rust];

export function findeKurs(id: string): Kurs | undefined {
  return kurse.find((k) => k.id === id);
}
