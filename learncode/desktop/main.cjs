/**
 * LearnCode als Desktop-Programm: eine Electron-Hülle um die gebaute Web-App (Ordner app/).
 *
 * Die App braucht Web Worker und WebAssembly (Python, JavaScript). Beides funktioniert nicht über file://,
 * deshalb liefert ein kleiner lokaler Server (nur 127.0.0.1) die Dateien aus. Der Port ist fest, damit
 * der gespeicherte Fortschritt (localStorage gehört zur Adresse) bei jedem Start erhalten bleibt.
 */
const { app, BrowserWindow, shell, Menu } = require('electron');
const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');

const PORT = 47831;
const ROOT = path.join(__dirname, 'app');
const MIME = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8', '.json': 'application/json', '.svg': 'image/svg+xml', '.wasm': 'application/wasm',
  '.zip': 'application/zip', '.png': 'image/png', '.ico': 'image/x-icon',
};

function antwort(req, res) {
  let pfad = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
  if (pfad.endsWith('/')) pfad += 'index.html';
  const datei = path.normalize(path.join(ROOT, pfad));
  if (!datei.startsWith(ROOT + path.sep)) {
    res.writeHead(403).end();
    return;
  }
  fs.readFile(datei, (err, daten) => {
    if (err) {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' }).end('Nicht gefunden');
      return;
    }
    res.writeHead(200, { 'Content-Type': MIME[path.extname(datei).toLowerCase()] || 'application/octet-stream' }).end(daten);
  });
}

/** Startet den Server auf dem festen Port; ist er belegt, auf einem freien (dann geht der Fortschritt dieser Sitzung getrennt). */
function starteServer() {
  return new Promise((resolve, reject) => {
    const versuche = (port) => {
      const server = http.createServer(antwort);
      server.once('error', (e) => (e.code === 'EADDRINUSE' && port !== 0 ? versuche(0) : reject(e)));
      server.listen(port, '127.0.0.1', () => resolve(server));
    };
    versuche(PORT);
  });
}

async function oeffneFenster() {
  const server = await starteServer();
  const ursprung = `http://127.0.0.1:${server.address().port}`;
  const fenster = new BrowserWindow({
    width: 1360, height: 900, minWidth: 420, minHeight: 600,
    title: 'LearnCode', autoHideMenuBar: true, backgroundColor: '#0e1120',
    webPreferences: { contextIsolation: true, nodeIntegration: false, sandbox: true },
  });
  Menu.setApplicationMenu(null);
  // Externe Links (z. B. aus Lektionen) im normalen Browser öffnen, nie im App-Fenster.
  fenster.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) shell.openExternal(url);
    return { action: 'deny' };
  });
  fenster.webContents.on('will-navigate', (e, url) => {
    if (!url.startsWith(ursprung)) {
      e.preventDefault();
      if (/^https?:\/\//.test(url)) shell.openExternal(url);
    }
  });
  app.on('before-quit', () => server.close());
  await fenster.loadURL(`${ursprung}/index.html`);
}

if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => {
    const f = BrowserWindow.getAllWindows()[0];
    if (f) {
      if (f.isMinimized()) f.restore();
      f.focus();
    }
  });
  app.whenReady().then(oeffneFenster);
  app.on('window-all-closed', () => app.quit());
}
