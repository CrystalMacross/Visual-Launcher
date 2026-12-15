/* LearnCode – JavaScript-Runner. Läuft in einem Web Worker, damit Endlosschleifen die Seite nicht blockieren. */
'use strict';

function istBezeichner(k) {
  return /^[A-Za-z_$][\w$]*$/.test(k);
}

// Gibt Werte ähnlich wie Node.js' console.log aus.
function zeige(v, tiefe, gesehen) {
  const oben = tiefe === 0;
  switch (typeof v) {
    case 'string':
      return oben ? v : "'" + v.replace(/\\/g, '\\\\').replace(/'/g, "\\'").replace(/\n/g, '\\n') + "'";
    case 'number':
      return Object.is(v, -0) ? '-0' : String(v);
    case 'bigint':
      return v + 'n';
    case 'undefined':
    case 'boolean':
      return String(v);
    case 'symbol':
      return v.toString();
    case 'function':
      return v.name ? '[Function: ' + v.name + ']' : '[Function (anonymous)]';
  }
  if (v === null) return 'null';
  if (gesehen.includes(v)) return '[Circular]';
  if (v instanceof Error) return v.name + ': ' + v.message;
  if (v instanceof Date) return isNaN(v) ? 'Invalid Date' : v.toISOString();
  if (v instanceof RegExp) return String(v);
  const rein = (x) => zeige(x, tiefe + 1, gesehen.concat([v]));
  if (Array.isArray(v)) {
    if (tiefe > 2) return '[Array]';
    if (v.length === 0) return '[]';
    const teile = v.slice(0, 100).map(rein);
    if (v.length > 100) teile.push('... ' + (v.length - 100) + ' more items');
    return '[ ' + teile.join(', ') + ' ]';
  }
  if (v instanceof Map) {
    if (tiefe > 2) return '[Map]';
    const teile = [...v].map(([k, w]) => rein(k) + ' => ' + rein(w));
    return 'Map(' + v.size + ') ' + (teile.length ? '{ ' + teile.join(', ') + ' }' : '{}');
  }
  if (v instanceof Set) {
    if (tiefe > 2) return '[Set]';
    const teile = [...v].map(rein);
    return 'Set(' + v.size + ') ' + (teile.length ? '{ ' + teile.join(', ') + ' }' : '{}');
  }
  if (tiefe > 2) return '[Object]';
  const schluessel = Object.keys(v);
  if (schluessel.length === 0) return '{}';
  const teile = schluessel.map((k) => (istBezeichner(k) ? k : "'" + k + "'") + ': ' + rein(v[k]));
  return '{ ' + teile.join(', ') + ' }';
}

function formatiere(args) {
  return args.map((a) => zeige(a, 0, [])).join(' ');
}

self.onmessage = async (e) => {
  const code = e.data.code;
  const senden = (art, text) => self.postMessage({ art, text });

  const ausgabe = (...a) => senden('out', formatiere(a));
  const fehlerAusgabe = (...a) => senden('err', formatiere(a));
  self.console = Object.assign(Object.create(null), {
    log: ausgabe, info: ausgabe, debug: ausgabe, table: ausgabe,
    warn: fehlerAusgabe, error: fehlerAusgabe,
  });

  // Offene Timer merken, damit setTimeout-Beispiele zu Ende laufen dürfen.
  let offen = 0;
  const echtesTimeout = self.setTimeout.bind(self);
  self.setTimeout = (fn, ms, ...rest) => {
    offen++;
    return echtesTimeout(() => {
      try { typeof fn === 'function' && fn(...rest); }
      catch (err) { senden('fehler', (err && err.name || 'Error') + ': ' + (err && err.message)); }
      finally { offen--; }
    }, ms);
  };

  const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
  let programm;
  try {
    programm = new AsyncFunction(code);
  } catch (err) {
    self.postMessage({ art: 'fertig', ok: false, fehlerArt: 'syntax', name: err.name, text: err.message });
    return;
  }
  try {
    await programm();
    const ende = Date.now() + 3000;
    while (offen > 0 && Date.now() < ende) await new Promise((r) => echtesTimeout(r, 10));
    self.postMessage({ art: 'fertig', ok: true });
  } catch (err) {
    const name = err && err.name ? err.name : 'Error';
    const text = err && err.message !== undefined ? err.message : String(err);
    self.postMessage({ art: 'fertig', ok: false, fehlerArt: 'laufzeit', name, text });
  }
};
