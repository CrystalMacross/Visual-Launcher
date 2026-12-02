import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import { getJson, downloadAll, DownloadItem } from './net';
import { runtimes } from './paths';

/** Java runtimes are taken from Mojang's own runtime service, exactly like the official launcher. */
const ALL = 'https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json';

function platform(): string {
	const a = process.arch;
	switch (process.platform) {
		case 'win32': return a === 'arm64' ? 'windows-arm64' : a === 'ia32' ? 'windows-x86' : 'windows-x64';
		case 'darwin': return a === 'arm64' ? 'mac-os-arm64' : 'mac-os';
		default: return a === 'ia32' ? 'linux-i386' : 'linux';
	}
}

export function javaBinary(component: string): string {
	const base = path.join(runtimes(), component);
	if (process.platform === 'win32') return path.join(base, 'bin', 'java.exe');
	if (process.platform === 'darwin') return path.join(base, 'jre.bundle', 'Contents', 'Home', 'bin', 'java');
	return path.join(base, 'bin', 'java');
}

export async function ensureJava(component: string, progress: (label: string, done: number, total: number) => void): Promise<string> {
	const bin = javaBinary(component);
	const marker = path.join(runtimes(), component, '.installed');
	if (fs.existsSync(bin) && fs.existsSync(marker)) return bin;

	const all = await getJson<any>(ALL);
	const entry = all[platform()]?.[component]?.[0];
	if (!entry) throw new Error(`Für dieses System gibt es keine Java-Laufzeit "${component}".`);
	const manifest = await getJson<any>(entry.manifest.url);
	const base = path.join(runtimes(), component);
	const items: DownloadItem[] = [];
	const exec: string[] = [];
	for (const [rel, f] of Object.entries<any>(manifest.files)) {
		const target = path.join(base, rel);
		if (f.type === 'directory') await fsp.mkdir(target, { recursive: true });
		else if (f.type === 'file') {
			items.push({ url: f.downloads.raw.url, file: target, sha1: f.downloads.raw.sha1, size: f.downloads.raw.size });
			if (f.executable) exec.push(target);
		}
	}
	await downloadAll(items, (d, t) => progress(`Java ${entry.version.name}`, d, t), 24);
	// symlinks (macOS/Linux only)
	if (process.platform !== 'win32') {
		for (const [rel, f] of Object.entries<any>(manifest.files)) {
			if (f.type !== 'link') continue;
			const target = path.join(base, rel);
			try { await fsp.symlink(f.target, target); } catch {}
		}
		for (const e of exec) await fsp.chmod(e, 0o755);
	}
	await fsp.writeFile(marker, entry.version.name);
	return bin;
}
