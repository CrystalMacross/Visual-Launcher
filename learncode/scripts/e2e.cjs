/**
 * End-to-End-Test: spielt JEDE Lektion wie ein Lernender durch (im echten Browser).
 *   1. Beispiel ausführen  → muss ohne Fehler laufen
 *   2. Startcode prüfen    → darf NICHT bestehen
 *   3. Lösung übernehmen & prüfen → muss bestehen
 * Danach ein paar Verhaltenstests (Endlosschleife, Fehlererklärungen, Vorschau, Speichern).
 *
 * Voraussetzungen: `npm run build`, Playwright (npm i -D playwright) und für Rust ein lokales `rustc`
 * (der Test ersetzt den Online-Compiler durch dein lokales rustc, damit nichts ins Internet geht).
 *
 *   npm run test:e2e                       # alles
 *   E2E_KURS=python,html npm run test:e2e  # nur bestimmte Kurse
 */
const { spawn, execFile } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { promisify } = require('node:util');
const execFileP = promisify(execFile);
const { chromium } = require('playwright');

const WURZEL = path.join(__dirname, '..');
const PORT = Number(process.env.E2E_PORT || 4173);
const BASE = process.env.E2E_URL || `http://localhost:${PORT}/`;
const NUR = process.env.E2E_KURS ? process.env.E2E_KURS.split(',') : null;
const probleme = [];
let erwarteNetzfehler = false; // true, solange der Test absichtlich eine Verbindung abbricht
const melde = (text) => {
  probleme.push(text);
  console.log(`  ✗ ${text}`);
};

async function starteServer() {
  if (process.env.E2E_URL) return null;
  const vite = path.join(WURZEL, 'node_modules', 'vite', 'bin', 'vite.js');
  const proc = spawn(process.execPath, [vite, 'preview', '--port', String(PORT), '--strictPort'], { cwd: WURZEL });
  await new Promise((resolve, reject) => {
    const t = setTimeout(() => reject(new Error('Vorschau-Server startet nicht')), 20000);
    proc.stdout.on('data', (d) => /Local/.test(String(d)) && (clearTimeout(t), resolve()));
    proc.on('exit', (c) => reject(new Error(`Vorschau-Server beendet (${c}) – wurde „npm run build“ ausgeführt?`)));
  });
  return proc;
}

/** Ersetzt play.rust-lang.org durch das lokale rustc – gleiches Antwortformat wie der echte Server. */
async function rustAttrappe(page) {
  if (process.env.E2E_RUST === 'echt') {
    console.log('! Rust-Lektionen laufen gegen den ECHTEN play.rust-lang.org (bitte sparsam: E2E_KURS=rust).');
    return true;
  }
  try {
    await execFileP('rustc', ['--version']);
  } catch {
    console.log('! rustc nicht gefunden – Rust-Lektionen werden übersprungen.');
    return false;
  }
  const cors = { 'access-control-allow-origin': '*', 'access-control-allow-headers': '*', 'access-control-allow-methods': 'POST, OPTIONS' };
  await page.route('https://play.rust-lang.org/execute', async (route) => {
    const req = route.request();
    if (req.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: cors });
    const { code } = JSON.parse(req.postData());
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'lc-rust-'));
    fs.mkdirSync(path.join(dir, 'src'));
    fs.writeFileSync(path.join(dir, 'src', 'main.rs'), code);
    let antwort;
    try {
      await execFileP('rustc', ['--edition', '2021', 'src/main.rs', '-o', 'out'], { cwd: dir, timeout: 60000 });
      let stdout = '', stderr = '', success = true, exitDetail = 'exit status: 0';
      try {
        ({ stdout, stderr } = await execFileP(path.join(dir, 'out'), [], { timeout: 4000 }));
      } catch (e) {
        if (e.killed) {
          // Wie der echte Server: HTTP 500 mit JSON-Fehler, wenn das Programm zu lange läuft.
          await route.fulfill({ status: 500, contentType: 'application/json', headers: cors, body: JSON.stringify({ error: 'The operation timed out: deadline has elapsed' }) });
          return;
        }
        success = false; stdout = e.stdout || ''; stderr = e.stderr || ''; exitDetail = `Exited with status ${e.code}`;
      }
      antwort = {
        success, exitDetail, stdout,
        stderr: `   Compiling playground v0.0.1 (/playground)\n    Finished \`dev\` profile target(s) in 0.5s\n     Running \`target/debug/playground\`\n${stderr}`,
      };
    } catch (e) {
      antwort = {
        success: false, exitDetail: 'exit status: 101', stdout: '',
        stderr: `   Compiling playground v0.0.1 (/playground)\n${e.stderr || e.message}\nerror: could not compile \`playground\` (bin "playground") due to 1 previous error\n`,
      };
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
    await route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: JSON.stringify(antwort) });
  });
  return true;
}

const nr = (page) => page.$eval('[data-testid=ergebnis]', (e) => Number(e.dataset.nr));
async function warteAufPruefung(page, vorher) {
  await page.waitForFunction((v) => Number(document.querySelector('[data-testid=ergebnis]')?.dataset.nr) > v, vorher, { timeout: 90000 });
  return page.$eval('[data-testid=ergebnis]', (e) => e.dataset.state);
}
async function oeffne(page, hash, titel) {
  await page.goto(BASE + hash);
  if (titel) await page.waitForFunction((t) => document.querySelector('#titel')?.textContent.includes(t), titel, { timeout: 10000 });
}
async function setzeCode(page, code) {
  await page.click('.editor .cm-content');
  await page.keyboard.press('Control+A');
  await page.keyboard.insertText(code);
}
async function ziele(page) {
  return page.$$eval('[data-testid=ziele] li', (lis) => lis.map((li) => `${li.dataset.zustand === 'ok' ? '✓' : li.dataset.zustand === 'fehl' ? '✗' : '○'} ${li.textContent}`));
}

async function spieleLektion(page, kurs, lektion) {
  const wo = `${kurs}/${lektion.id}`;
  await oeffne(page, `#/kurs/${kurs}/${lektion.id}`, lektion.titel);
  const istHtml = kurs === 'html';

  // 1) Beispiel
  if (!istHtml) {
    await page.click('[data-testid=btn-beispiel]');
    await page.waitForSelector('[data-testid=beispiel-ausgabe][data-ok]', { timeout: 90000 });
    if ((await page.getAttribute('[data-testid=beispiel-ausgabe]', 'data-ok')) !== 'true') {
      melde(`${wo}: Das Beispiel läuft nicht: ${(await page.innerText('[data-testid=beispiel-ausgabe]')).replace(/\n/g, ' | ')}`);
    } else if ((await page.innerText('[data-testid=beispiel-ausgabe]')).trim() === '') {
      melde(`${wo}: Das Beispiel gibt nichts aus`);
    }
  }

  // 2) Startcode darf nicht bestehen
  let n = await nr(page);
  await page.click('[data-testid=btn-pruefen]');
  const startZustand = await warteAufPruefung(page, n);
  if (startZustand === 'ok') melde(`${wo}: Der Startcode besteht die Prüfung schon`);

  // 3) Lösung muss bestehen
  await page.click('[data-testid=loesung] summary');
  await page.click('[data-testid=btn-loesung-uebernehmen]');
  n = await nr(page);
  await page.click('[data-testid=btn-pruefen]');
  const zustand = await warteAufPruefung(page, n);
  if (zustand !== 'ok') {
    const aus = istHtml ? '' : (await page.innerText('[data-testid=aufgabe-ausgabe]')).replace(/\n/g, ' | ');
    melde(`${wo}: Die Lösung besteht nicht (${zustand})\n      ${(await ziele(page)).join('\n      ')}\n      Ausgabe: ${aus}`);
  } else {
    console.log(`  ✓ ${wo}  (Start: ${startZustand})`);
  }
}

async function verhalten(page, hatRust) {
  console.log('\nVerhaltenstests');
  const pruefe = (bedingung, text) => (bedingung ? console.log(`  ✓ ${text}`) : melde(text));

  // JavaScript: Endlosschleife wird abgebrochen
  await oeffne(page, '#/kurs/javascript/js-ausgabe', 'Text ausgeben');
  await setzeCode(page, 'while (true) {}');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 15000 });
  pruefe(/Zeitüberschreitung/.test(await page.innerText('[data-testid=aufgabe-ausgabe]')), 'JS: Endlosschleife wird mit Zeitüberschreitung beendet');

  // JavaScript: Fehler werden erklärt
  await setzeCode(page, 'console.log(nme);');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]');
  let text = await page.innerText('[data-testid=aufgabe-ausgabe]');
  pruefe(/ReferenceError/.test(text) && /💡/.test(text), 'JS: ReferenceError wird auf Deutsch erklärt');

  // JavaScript: Objekte, Arrays, console.error
  await setzeCode(page, 'console.log([1, "a"], { x: 1, y: [2] }); console.error("warnung"); console.log(`${1 + 1}`);');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=true]');
  text = await page.innerText('[data-testid=aufgabe-ausgabe]');
  pruefe(text.includes("[ 1, 'a' ] { x: 1, y: [ 2 ] }") && text.includes('2') && text.includes('warnung'), 'JS: console.log formatiert Arrays/Objekte wie Node.js');

  // Python: Syntaxfehler, NameError, Endlosschleife mit Neustart
  await oeffne(page, '#/kurs/python/py-ausgabe', 'Text ausgeben');
  await setzeCode(page, 'print("hi');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 60000 });
  text = await page.innerText('[data-testid=aufgabe-ausgabe]');
  pruefe(/Schreibweise/.test(text) && /Zeile 1/.test(text) && /💡/.test(text), 'Python: Syntaxfehler zeigt Zeile und Erklärung');

  await setzeCode(page, 'print(x)');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForFunction(() => /NameError/.test(document.querySelector('[data-testid=aufgabe-ausgabe]')?.textContent || ''));
  pruefe(/„x“/.test(await page.innerText('[data-testid=aufgabe-ausgabe]')), 'Python: NameError wird erklärt');

  await setzeCode(page, 'print("a", end="")');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=true]');
  pruefe((await page.innerText('[data-testid=aufgabe-ausgabe]')).trim() === 'a', 'Python: Ausgabe ohne Zeilenumbruch geht nicht verloren');

  await setzeCode(page, 'print("start")\nwhile True:\n    pass');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 30000 });
  text = await page.innerText('[data-testid=aufgabe-ausgabe]');
  pruefe(/Zeitüberschreitung/.test(text) && /start/.test(text), 'Python: Endlosschleife wird abgebrochen (Teilausgabe bleibt)');

  await setzeCode(page, 'print(1 + 1)');
  await page.click('[data-testid=btn-ausfuehren]');
  await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=true]', { timeout: 60000 });
  pruefe((await page.innerText('[data-testid=aufgabe-ausgabe]')).trim() === '2', 'Python: Nach dem Abbruch startet der Runner neu');

  // Rust: Compilerfehler werden erklärt
  if (hatRust) {
    await oeffne(page, '#/kurs/rust/rs-variablen', 'Variablen');
    await setzeCode(page, 'fn main() {\n    let x = 5;\n    x = 6;\n    println!("{}", x);\n}');
    await page.click('[data-testid=btn-ausfuehren]');
    await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 60000 });
    text = await page.innerText('[data-testid=aufgabe-ausgabe]');
    pruefe(/Compiler/.test(text) && /unveränderlich/.test(text) && /E0384/.test(text), 'Rust: Compilerfehler E0384 wird erklärt');
    pruefe(/Zeile 3/.test(text), 'Rust: Fehlerzeile wird angezeigt');

    await setzeCode(page, 'fn main() {\n    println!("los");\n    loop {}\n}');
    erwarteNetzfehler = true; // der Server antwortet absichtlich mit HTTP 500 – Chromium meldet das in der Konsole
    await page.click('[data-testid=btn-ausfuehren]');
    await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 60000 });
    text = await page.innerText('[data-testid=aufgabe-ausgabe]');
    pruefe(/Zeitüberschreitung/.test(text) && !/Rust-Server hat mit Fehler/.test(text), 'Rust: Endlosschleife wird als Zeitüberschreitung erklärt (nicht als Serverfehler)');
    erwarteNetzfehler = false;

    await setzeCode(page, 'fn main() {\n    let v = vec![1, 2, 3];\n    let i = v.len() + 2;\n    println!("start");\n    println!("{}", v[i]);\n}');
    await page.click('[data-testid=btn-ausfuehren]');
    await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 60000 });
    text = await page.innerText('[data-testid=aufgabe-ausgabe]');
    pruefe(/start/.test(text) && /Zeile 5/.test(text) && /außerhalb der Liste/.test(text), 'Rust: Absturz (panic) zeigt Teilausgabe, Zeile und Erklärung');
  }

  // Rust-Server nicht erreichbar → freundliche Meldung
  {
    await oeffne(page, '#/kurs/rust/rs-hallo', 'Hallo Welt');
    await page.unroute('https://play.rust-lang.org/execute');
    await page.route('https://play.rust-lang.org/execute', (r) => r.abort('failed'));
    erwarteNetzfehler = true;
    await page.click('[data-testid=btn-ausfuehren]');
    await page.waitForSelector('[data-testid=aufgabe-ausgabe][data-ok=false]', { timeout: 20000 });
    pruefe(/Internetverbindung/.test(await page.innerText('[data-testid=aufgabe-ausgabe]')), 'Rust: Ohne Verbindung erscheint eine verständliche Meldung');
    erwarteNetzfehler = false;
  }

  // HTML: Live-Vorschau
  await oeffne(page, '#/kurs/html/html-erste-seite', 'erste Webseite');
  await setzeCode(page, '<h1 id="x">Live!</h1>');
  await page.waitForFunction(() => document.querySelector('[data-testid=aufgabe-vorschau]')?.contentDocument?.querySelector('#x')?.textContent === 'Live!', null, { timeout: 5000 }).then(
    () => console.log('  ✓ HTML: Vorschau aktualisiert sich beim Tippen'),
    () => melde('HTML: Vorschau aktualisiert sich nicht'),
  );

  // Entwurf bleibt nach dem Neuladen erhalten
  await page.waitForTimeout(600);
  await page.reload();
  await page.waitForSelector('.editor .cm-content');
  pruefe((await page.innerText('.editor .cm-content')).includes('Live!'), 'Entwurf bleibt nach dem Neuladen erhalten');
}

(async () => {
  const server = await starteServer();
  const browser = await chromium.launch();
  const kontext = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await kontext.newPage();
  page.on('pageerror', (e) => melde(`Seitenfehler: ${e.message}`));
  page.on('console', (m) => m.type() === 'error' && !(erwarteNetzfehler && /ERR_FAILED|status of 500/.test(m.text())) && melde(`Konsole: ${m.text()}`));
  page.on('dialog', (d) => d.accept());
  const hatRust = await rustAttrappe(page);

  try {
    await page.goto(BASE);
    await page.waitForSelector('[data-testid^=kurs-]');
    const kurse = await page.$$eval('[data-testid^=kurs-]', (as) => as.map((a) => a.dataset.testid.replace('kurs-', '')));
    console.log(`Kurse: ${kurse.join(', ')}`);

    for (const kurs of kurse) {
      if (NUR && !NUR.includes(kurs)) continue;
      if (kurs === 'rust' && !hatRust) continue;
      console.log(`\n${kurs}`);
      await page.goto(`${BASE}#/kurs/${kurs}`);
      await page.waitForSelector('.lektionsliste a');
      const lektionen = await page.$$eval('.lektionsliste a', (as) => as.map((a) => ({ id: a.getAttribute('href').split('/').pop(), titel: a.querySelector('span:last-child').textContent })));
      for (const l of lektionen) {
        try {
          await spieleLektion(page, kurs, l);
        } catch (e) {
          melde(`${kurs}/${l.id}: Test abgebrochen – ${e.message.split('\n')[0]}`);
        }
      }
      await page.goto(BASE);
      await page.waitForSelector(`[data-testid=kurs-${kurs}]`);
      const karte = await page.innerText(`[data-testid=kurs-${kurs}]`);
      const m = karte.match(/(\d+) von (\d+) Lektionen/);
      if (!m || m[1] !== m[2] || Number(m[2]) !== lektionen.length) melde(`${kurs}: Fortschritt auf der Startseite stimmt nicht („${m && m[0]}“)`);
    }

    if (!NUR) await verhalten(page, hatRust);
  } catch (e) {
    melde(`Test abgebrochen: ${e.stack || e.message}`);
  } finally {
    await browser.close();
    if (server) server.kill();
  }

  console.log(probleme.length ? `\n✗ ${probleme.length} Problem(e)` : '\n✓ Alles in Ordnung');
  process.exit(probleme.length ? 1 : 0);
})();
