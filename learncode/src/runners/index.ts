import type { RunResult, Sprache, StatusFn } from '../types';
import { runJs } from './jsRunner';
import { runPython } from './pythonRunner';
import { runRust } from './rustRunner';

export { pythonVorwaermen } from './pythonRunner';

/** Führt Programmcode aus. (HTML wird nicht „ausgeführt“, sondern als Vorschau gezeigt.) */
export function fuehreAus(sprache: Sprache, code: string, onStatus?: StatusFn): Promise<RunResult> {
  switch (sprache) {
    case 'python':
      return runPython(code, onStatus);
    case 'javascript':
      return runJs(code, onStatus);
    case 'rust':
      return runRust(code, onStatus);
    case 'html':
      return Promise.resolve({ ok: true, stdout: '' });
  }
}
