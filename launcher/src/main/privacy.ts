import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import AdmZip from 'adm-zip';
import { root, dataFile, instancesDir, shared, runtimes } from './paths';
import { listAccounts, removeAllAccounts } from './auth';
import { settings, consent } from './store';
import * as instances from './instances';

/**
 * GDPR helpers. The launcher has no server and no telemetry: all personal data
 * lives on this computer. Users can export it (Art. 15/20) and erase it (Art. 17).
 */

export function overview() {
	return {
		dataFolder: root(),
		accounts: listAccounts().map(a => ({ name: a.name, uuid: a.id })),
		consent: consent.get(),
		settings: settings.get(),
		instances: instances.list().map(i => ({ name: i.name, minecraft: i.mc, loader: i.loader, created: i.created, lastPlayed: i.lastPlayed })),
	};
}

export async function exportTo(file: string) {
	const zip = new AdmZip();
	zip.addFile('personal-data.json', Buffer.from(JSON.stringify(overview(), null, 2)));
	zip.addFile('README.txt', Buffer.from(
		'Export aller personenbezogenen Daten, die der 3434 Launcher auf diesem Computer speichert.\n' +
		'Zugangs-Tokens sind aus Sicherheitsgründen nicht enthalten; sie liegen verschlüsselt in accounts.dat.\n'));
	zip.writeZip(file);
}

/** scope "accounts": sign out everywhere; "all": delete every file the launcher created. */
export async function erase(scope: 'accounts' | 'all') {
	removeAllAccounts();
	if (scope === 'accounts') return;
	consent.revoke();
	for (const f of ['settings.json', 'accounts.dat']) await fsp.rm(dataFile(f), { force: true });
	for (const d of [instancesDir(), shared(), runtimes(), path.join(root(), 'logs')]) await fsp.rm(d, { recursive: true, force: true });
	// Electron's own caches (cookies, local storage) of this app
	for (const d of ['Cache', 'Code Cache', 'GPUCache', 'Local Storage', 'Session Storage', 'Network', 'blob_storage'])
		if (fs.existsSync(path.join(root(), d))) await fsp.rm(path.join(root(), d), { recursive: true, force: true }).catch(() => {});
}
