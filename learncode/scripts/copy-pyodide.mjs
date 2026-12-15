// Kopiert die Python-Laufzeit (Pyodide) aus node_modules nach public/pyodide,
// damit LearnCode Python komplett im Browser ausführen kann – ohne Server und ohne CDN.
import { cpSync, existsSync, mkdirSync, readdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const wurzel = join(dirname(fileURLToPath(import.meta.url)), '..');
const quelle = join(wurzel, 'node_modules', 'pyodide');
const ziel = join(wurzel, 'public', 'pyodide');
const dateien = /^(pyodide\.js|pyodide\.mjs|pyodide\.asm\.(m?js|wasm)|python_stdlib\.zip|pyodide-lock\.json)$/;

if (!existsSync(quelle)) {
  console.warn('[assets] node_modules/pyodide fehlt – bitte zuerst `npm install` ausführen.');
  process.exit(0);
}
mkdirSync(ziel, { recursive: true });
let kopiert = 0;
for (const name of readdirSync(quelle)) {
  if (!dateien.test(name)) continue;
  const von = join(quelle, name);
  const nach = join(ziel, name);
  if (existsSync(nach) && statSync(nach).size === statSync(von).size) continue;
  cpSync(von, nach);
  kopiert++;
}
console.log(`[assets] Pyodide bereit (${kopiert} Dateien kopiert).`);
