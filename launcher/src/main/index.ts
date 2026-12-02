import { app, BrowserWindow, ipcMain, shell, dialog, session } from 'electron';
import path from 'node:path';
import os from 'node:os';
import fs from 'node:fs';
import { ChildProcess } from 'node:child_process';
import * as auth from './auth';
import * as game from './game';
import * as instances from './instances';
import * as modrinth from './modrinth';
import * as privacy from './privacy';
import { settings, consent, LEGAL_VERSION, Settings } from './store';
import { discord } from './discord';
import { config } from './config';
import { gameDir, resource, instanceDir } from './paths';

app.setAppUserModelId('net.c3434.launcher');
if (!app.requestSingleInstanceLock()) app.quit();

let win: BrowserWindow | null = null;
const running = new Map<string, { proc: ChildProcess; started: number }>();

function createWindow() {
	win = new BrowserWindow({
		width: 1280, height: 800, minWidth: 980, minHeight: 640,
		frame: false, backgroundColor: '#07080a', show: false, title: '3434 Launcher',
		icon: resource('icon.png'),
		webPreferences: { preload: path.join(__dirname, '../preload/index.js'), contextIsolation: true, sandbox: true, nodeIntegration: false },
	});
	win.once('ready-to-show', () => win?.show());
	// external links open in the browser, never inside the launcher
	win.webContents.setWindowOpenHandler(({ url }) => {
		if (/^https:\/\//.test(url)) shell.openExternal(url);
		return { action: 'deny' };
	});
	win.webContents.on('will-navigate', e => e.preventDefault());
	const dev = process.env.VITE_DEV_SERVER_URL;
	if (dev) win.loadURL(dev);
	else win.loadFile(path.join(__dirname, '../renderer/index.html'));
	win.on('maximize', () => send('window', { maximized: true }));
	win.on('unmaximize', () => send('window', { maximized: false }));
}

function send(channel: string, data: unknown) { win?.webContents.send(channel, data); }

function idleActivity() {
	discord.set({ details: 'Im Launcher', state: running.size ? undefined : 'Bereit zum Spielen', startTimestamp: Date.now(), largeImageText: '3434 Launcher' });
}

app.on('second-instance', () => { if (win) { if (win.isMinimized()) win.restore(); win.focus(); } });
app.on('window-all-closed', () => { discord.setEnabled(false); app.quit(); });

app.whenReady().then(() => {
	// strict CSP for the UI: scripts only from the app itself; images may come from Modrinth's CDN and Mojang's skin server
	session.defaultSession.webRequest.onHeadersReceived((d, cb) => {
		if (!d.url.startsWith('file://') && !d.url.startsWith('http://localhost')) return cb({ responseHeaders: d.responseHeaders });
		cb({ responseHeaders: { ...d.responseHeaders, 'Content-Security-Policy': [
			"default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://cdn.modrinth.com https://textures.minecraft.net; " +
			"font-src 'self' data:; connect-src 'self' ws://localhost:*",
		] } });
	});
	createWindow();
	if (consent.get() && settings.get().discordRpc) { discord.setEnabled(true); idleActivity(); }
});

// ---------------------------------------------------------------- ipc

type Handler = (...args: any[]) => any;
const handle = (ch: string, fn: Handler) => ipcMain.handle(ch, async (_e, ...args) => {
	try { return { ok: true, value: await fn(...args) }; }
	catch (e: any) { console.error(ch, e); return { ok: false, error: e?.message ?? String(e) }; }
});

const task = (id: string) => (label: string, done: number, total: number) => send('task', { id, label, done, total });

// window
handle('win:minimize', () => win?.minimize());
handle('win:maximize', () => win?.isMaximized() ? win.unmaximize() : win?.maximize());
handle('win:close', () => win?.close());
handle('app:info', () => ({
	version: app.getVersion(), legalVersion: LEGAL_VERSION, platform: process.platform,
	msConfigured: !!auth.clientId(), msBuiltIn: !!config.microsoftClientId, discordConfigured: discord.available(), mcVersion: config.minecraftVersion,
	totalMemMb: Math.floor(os.totalmem() / 1024 / 1024),
}));
handle('app:openExternal', (url: string) => { if (/^https:\/\//.test(url)) shell.openExternal(url); });
handle('app:legal', (doc: 'terms-of-use' | 'terms-of-service' | 'privacy') => fs.readFileSync(resource('legal', `${doc}.md`), 'utf8'));

// consent (GDPR)
handle('consent:get', () => consent.get());
handle('consent:accept', (opts: { discordRpc: boolean }) => {
	const c = consent.accept();
	const s = settings.set({ discordRpc: !!opts?.discordRpc });
	discord.setEnabled(s.discordRpc);
	if (s.discordRpc) idleActivity();
	return c;
});
handle('consent:revoke', () => { consent.revoke(); discord.setEnabled(false); settings.set({ discordRpc: false }); });

// settings
handle('settings:get', () => settings.get());
handle('settings:setAzureClientId', (id: string) => {
	const v = String(id ?? '').trim();
	if (v && !auth.isValidClientId(v)) throw new Error('Das ist keine gültige Client-ID. Sie sieht aus wie 1a2b3c4d-1234-5678-9abc-def012345678.');
	return settings.set({ azureClientId: v });
});
handle('settings:set', (patch: Partial<Settings>) => {
	const s = settings.set(patch);
	if ('discordRpc' in patch) { discord.setEnabled(s.discordRpc); if (s.discordRpc) idleActivity(); }
	return s;
});

// accounts
handle('accounts:list', () => auth.listAccounts());
handle('accounts:login', () => auth.login(win));
handle('accounts:select', (id: string) => auth.setActive(id));
handle('accounts:remove', (id: string) => auth.removeAccount(id));

// versions
handle('versions:list', async () => (await game.versionList()).versions.map(v => ({ id: v.id, type: v.type })));
handle('versions:loaders', (loader: game.Loader, mc: string) => game.loaderVersions(loader, mc));

// instances
handle('instances:list', () => instances.list().map(i => ({ ...i, running: running.has(i.id) })));
handle('instances:create', (name: string, mc: string, loader: game.Loader, lv?: string) => instances.create(name, mc, loader, lv));
handle('instances:update', (id: string, patch: Partial<instances.Instance>) => instances.update(id, patch));
handle('instances:remove', (id: string) => instances.remove(id));
handle('instances:content', (id: string, kind: instances.ContentKind) => {
	if (id === instances.BUILTIN_ID && kind === 'mods') instances.syncClientJar();
	return instances.content(id, kind);
});
handle('instances:toggle', (id: string, kind: instances.ContentKind, file: string, on: boolean) => instances.toggleContent(id, kind, file, on));
handle('instances:removeContent', (id: string, kind: instances.ContentKind, file: string) => instances.removeContent(id, kind, file));
handle('instances:openFolder', (id: string) => shell.openPath(fs.existsSync(gameDir(id)) ? gameDir(id) : instanceDir(id)));
handle('instances:stop', (id: string) => running.get(id)?.proc.kill());

handle('instances:launch', async (id: string) => {
	if (running.has(id)) throw new Error('Diese Instanz läuft bereits.');
	const t = task(`launch:${id}`);
	let inst = instances.get(id);
	const account = await auth.activeSession();
	if (inst.builtin) {
		if (!inst.loaderVersion) inst = instances.update(id, { loaderVersion: await game.latestLoader('fabric', inst.mc) });
		instances.syncClientJar();
		if (!modrinth.hasProject(id, config.fabricApiProjectId)) {
			t('Fabric API', 0, 1);
			await modrinth.installProject(id, config.fabricApiProjectId, t);
		}
	}
	const installed = await game.install(inst.mc, inst.loader, inst.loaderVersion, t);
	const s = settings.get();
	const started = Date.now();
	const proc = game.launch(installed, {
		gameDir: gameDir(id), account, memoryMb: s.memoryMb, extraJvm: s.javaArgs,
		width: s.width, height: s.height, fullscreen: s.fullscreen,
		onLog: line => send('log', { id, line }),
		onExit: code => {
			running.delete(id);
			const cur = instances.get(id);
			instances.update(id, { playTimeMs: (cur.playTimeMs ?? 0) + (Date.now() - started) });
			send('instance', { id, running: false, code });
			if (win?.isMinimized()) win.restore();
			idleActivity();
		},
	});
	running.set(id, { proc, started });
	instances.update(id, { lastPlayed: new Date().toISOString() });
	send('instance', { id, running: true });
	discord.set({
		details: inst.builtin ? 'Spielt 3434 Client' : `Spielt ${inst.name}`,
		state: `Minecraft ${inst.mc}${inst.loader !== 'vanilla' ? ' · ' + inst.loader[0].toUpperCase() + inst.loader.slice(1) : ''}`,
		startTimestamp: started, largeImageText: '3434 Client',
	});
	t('Spiel läuft', 1, 1);
	if (s.afterLaunch === 'minimize') win?.minimize();
	return true;
});

// modrinth
handle('mr:search', (p: modrinth.SearchParams) => modrinth.search(p));
handle('mr:project', (id: string) => modrinth.project(id));
handle('mr:versions', (id: string, loaders?: string[], gv?: string[]) => modrinth.versions(id, loaders, gv));
handle('mr:categories', () => modrinth.categories());
handle('mr:install', (instId: string, projectId: string, versionId?: string) =>
	versionId ? modrinth.installVersion(instId, versionId, task(`install:${projectId}`)) : modrinth.installProject(instId, projectId, task(`install:${projectId}`)));
handle('mr:installModpack', async (versionId: string) => modrinth.installModpack(versionId, task(`modpack:${versionId}`)));

// privacy (GDPR)
handle('privacy:overview', () => privacy.overview());
handle('privacy:export', async () => {
	const r = await dialog.showSaveDialog(win!, { title: 'Daten exportieren', defaultPath: '3434-launcher-daten.zip', filters: [{ name: 'ZIP', extensions: ['zip'] }] });
	if (r.canceled || !r.filePath) return false;
	await privacy.exportTo(r.filePath);
	shell.showItemInFolder(r.filePath);
	return true;
});
handle('privacy:erase', async (scope: 'accounts' | 'all') => {
	if (scope === 'all') for (const r of running.values()) r.proc.kill();
	await privacy.erase(scope);
	if (scope === 'all') { discord.setEnabled(false); app.relaunch(); app.exit(0); }
});
