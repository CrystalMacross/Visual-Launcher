import type { Sprache } from '../types';

/**
 * Entfernt Kommentare aus Code, damit Prüfungen nicht durch auskommentierten Code
 * (z. B. `# print(6 * 7)`) ausgetrickst werden. Text in Anführungszeichen bleibt unverändert.
 */
export function ohneKommentare(code: string, sprache: Sprache): string {
  if (sprache === 'html') return code.replace(/<!--[\s\S]*?-->/g, '').replace(/\/\*[\s\S]*?\*\//g, '');
  const zeile = sprache === 'python' ? '#' : '//';
  const n = code.length;
  let aus = '';
  let i = 0;
  while (i < n) {
    const c = code[i];
    if (sprache === 'python' && (code.startsWith('"""', i) || code.startsWith("'''", i))) {
      const q = code.slice(i, i + 3);
      const j = code.indexOf(q, i + 3);
      const ende = j === -1 ? n : j + 3;
      aus += code.slice(i, ende);
      i = ende;
      continue;
    }
    const istText =
      c === '"' ||
      (c === "'" && (sprache !== 'rust' || /^'(\\.|[^\\'\n])'/.test(code.slice(i, i + 4)))) ||
      (c === '`' && sprache === 'javascript');
    if (istText) {
      let j = i + 1;
      while (j < n && code[j] !== c) {
        if (code[j] === '\\') j++;
        if (code[j] === '\n' && c !== '`' && sprache !== 'rust') break;
        j++;
      }
      aus += code.slice(i, Math.min(j + 1, n));
      i = j + 1;
      continue;
    }
    if (code.startsWith(zeile, i)) {
      while (i < n && code[i] !== '\n') i++;
      continue;
    }
    if (sprache !== 'python' && code.startsWith('/*', i)) {
      const j = code.indexOf('*/', i + 2);
      i = j === -1 ? n : j + 2;
      continue;
    }
    aus += c;
    i++;
  }
  return aus;
}
