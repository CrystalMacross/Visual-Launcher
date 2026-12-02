import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import { spawn, ChildProcess } from 'node:child_process';
import AdmZip from 'adm-zip';
import { getJson, download, downloadAll, DownloadItem } from './net';
import { shared } from './paths';
import { ensureJava } from './java';

export type Loader = 'vanilla' | 'fabric' | 'quilt';
export type Progress = (label: string, done: number, total: number) => void;

const MANIFEST = 'https://piston-meta.mojang.com/mc/game/version_manifest_v2.json';

export interface McVersion { id: string; type: string; url: string; releaseTime: string; }

let manifestCache: { at: number; versions: McVersion[]; latest: any } | null = null;
export async function versionList() {
	if (!manifestCache || Date.now() - manifestCache.at > 10 * 60_000) {
		const m = await getJson<any>(MANIFEST);
		manifestCache = { at: Date.now(), versions: m.versions, latest: m.latest };
	}
	return manifestCache;
}

export async function loaderVersions(loader: Loader, mc: string): Promise<string[]> {
	if (loader === 'fabric') return (await getJson<any[]>(`https://meta.fabricmc.net/v2/versions/loader/${mc}`)).map(x => x.loader.version);
	if (loader === 'quilt') return (await getJson<any[]>(`https://meta.quiltmc.org/v3/versions/loader/${mc}`)).map(x => x.loader.version);
	return [];
}

/** Default loader version: the newest stable one. */
export async function latestLoader(loader: Loader, mc: string): Promise<string> {
	if (loader === 'fabric') {
		const list = await getJson<any[]>(`https://meta.fabricmc.net/v2/versions/loader/${mc}`);
		const stable = list.find(x => x.loader.stable) ?? list[0];
		if (!stable) throw new Error(`Fabric unterstützt Minecraft ${mc} nicht.`);
		return stable.loader.version;
	}
	if (loader === 'quilt') {
		const list = await loaderVersions('quilt', mc);
		const stable = list.find(v => !/beta|pre/.test(v)) ?? list[0];
		if (!stable) throw new Error(`Quilt unterstützt Minecraft ${mc} nicht.`);
		return stable;
	}
	return '';
}

// ---------------------------------------------------------------- rules & helpers

const osName = process.platform === 'win32' ? 'windows' : process.platform === 'darwin' ? 'osx' : 'linux';
const osArch = process.arch === 'ia32' ? 'x86' : process.arch;

function allowed(rules: any[] | undefined, features: Record<string, boolean> = {}): boolean {
	if (!rules?.length) return true;
	let ok = false;
	for (const r of rules) {
		let match = true;
		if (r.os) {
			if (r.os.name && r.os.name !== osName) match = false;
			if (r.os.arch && r.os.arch !== osArch) match = false;
			if (r.os.version && !new RegExp(r.os.version).test(os.release())) match = false;
		}
		if (r.features) for (const [k, v] of Object.entries(r.features)) if (!!features[k] !== v) match = false;
		if (match) ok = r.action === 'allow';
	}
	return ok;
}

function mavenPath(name: string): string {
	const [group, artifact, version, classifier] = name.split(':');
	const ext = version.includes('@') ? version.split('@')[1] : 'jar';
	const ver = version.split('@')[0];
	const file = `${artifact}-${ver}${classifier ? '-' + classifier.split('@')[0] : ''}.${ext}`;
	return [...group.split('.'), artifact, ver, file].join('/');
}

const libKey = (name: string) => { const p = name.split(':'); return `${p[0]}:${p[1]}${p[3] ? ':' + p[3] : ''}`; };

const versionsDir = () => path.join(shared(), 'versions');
const librariesDir = () => path.join(shared(), 'libraries');
const assetsDir = () => path.join(shared(), 'assets');

async function readJson(file: string) { return JSON.parse(await fsp.readFile(file, 'utf8')); }

// ---------------------------------------------------------------- install

/** Resolves (and stores) the version json for vanilla or a loader profile, merged with its parent. */
async function resolveVersion(mc: string, loader: Loader, loaderVersion: string): Promise<any> {
	const vanillaFile = path.join(versionsDir(), mc, `${mc}.json`);
	let vanilla: any;
	if (fs.existsSync(vanillaFile)) vanilla = await readJson(vanillaFile);
	else {
		const entry = (await versionList()).versions.find(v => v.id === mc);
		if (!entry) throw new Error(`Minecraft ${mc} gibt es nicht.`);
		vanilla = await getJson(entry.url);
		await fsp.mkdir(path.dirname(vanillaFile), { recursive: true });
		await fsp.writeFile(vanillaFile, JSON.stringify(vanilla));
	}
	if (loader === 'vanilla') return vanilla;

	const id = `${loader}-loader-${loaderVersion}-${mc}`;
	const file = path.join(versionsDir(), id, `${id}.json`);
	let child: any;
	if (fs.existsSync(file)) child = await readJson(file);
	else {
		const url = loader === 'fabric'
			? `https://meta.fabricmc.net/v2/versions/loader/${mc}/${loaderVersion}/profile/json`
			: `https://meta.quiltmc.org/v3/versions/loader/${mc}/${loaderVersion}/profile/json`;
		child = await getJson(url);
		await fsp.mkdir(path.dirname(file), { recursive: true });
		await fsp.writeFile(file, JSON.stringify(child));
	}
	// merge: child libraries win over parent libraries with the same group:artifact
	const seen = new Set<string>();
	const libraries: any[] = [];
	for (const l of [...(child.libraries ?? []), ...(vanilla.libraries ?? [])]) {
		const k = libKey(l.name);
		if (seen.has(k)) continue;
		seen.add(k);
		libraries.push(l);
	}
	return {
		...vanilla,
		id: child.id ?? id,
		mainClass: child.mainClass ?? vanilla.mainClass,
		libraries,
		arguments: {
			game: [...(vanilla.arguments?.game ?? []), ...(child.arguments?.game ?? [])],
			jvm: [...(vanilla.arguments?.jvm ?? []), ...(child.arguments?.jvm ?? [])],
		},
		vanillaId: vanilla.id,
	};
}

interface LibPlan { classpath: string[]; downloads: DownloadItem[]; natives: string[]; }

function planLibraries(v: any): LibPlan {
	const plan: LibPlan = { classpath: [], downloads: [], natives: [] };
	for (const lib of v.libraries) {
		if (!allowed(lib.rules)) continue;
		const art = lib.downloads?.artifact;
		if (art?.url || (!lib.downloads && lib.name)) {
			const rel = art?.path ?? mavenPath(lib.name);
			const file = path.join(librariesDir(), rel);
			const url = art?.url ?? `${(lib.url ?? 'https://libraries.minecraft.net/').replace(/\/?$/, '/')}${rel}`;
			plan.downloads.push({ url, file, sha1: art?.sha1 ?? lib.sha1, size: art?.size ?? lib.size });
			plan.classpath.push(file);
		} else if (art?.path) {
			plan.classpath.push(path.join(librariesDir(), art.path));
		}
		// pre-1.19 style natives
		const nativeKey = lib.natives?.[osName]?.replace('${arch}', process.arch === 'ia32' ? '32' : '64');
		const nat = nativeKey && lib.downloads?.classifiers?.[nativeKey];
		if (nat) {
			const file = path.join(librariesDir(), nat.path);
			plan.downloads.push({ url: nat.url, file, sha1: nat.sha1, size: nat.size });
			plan.natives.push(file);
		}
	}
	return plan;
}

export interface Installed { version: any; java: string; classpath: string[]; nativesDir: string; logConfig?: string; }

export async function install(mc: string, loader: Loader, loaderVersion: string, progress: Progress): Promise<Installed> {
	progress('Version wird vorbereitet', 0, 1);
	const v = await resolveVersion(mc, loader, loaderVersion);
	const vanillaId = v.vanillaId ?? v.id;

	const java = await ensureJava(v.javaVersion?.component ?? 'jre-legacy', progress);

	const plan = planLibraries(v);
	const clientJar = path.join(versionsDir(), vanillaId, `${vanillaId}.jar`);
	plan.downloads.push({ url: v.downloads.client.url, file: clientJar, sha1: v.downloads.client.sha1, size: v.downloads.client.size });
	await downloadAll(plan.downloads, (d, t) => progress('Bibliotheken', d, t));

	// assets
	const idx = v.assetIndex;
	const indexFile = path.join(assetsDir(), 'indexes', `${idx.id}.json`);
	await download({ url: idx.url, file: indexFile, sha1: idx.sha1 });
	const index = await readJson(indexFile);
	const objects: DownloadItem[] = Object.values<any>(index.objects).map(o => ({
		url: `https://resources.download.minecraft.net/${o.hash.slice(0, 2)}/${o.hash}`,
		file: path.join(assetsDir(), 'objects', o.hash.slice(0, 2), o.hash), sha1: o.hash, size: o.size,
	}));
	// skip hashing of existing objects: their file name already is their hash
	const missing = objects.filter(o => !fs.existsSync(o.file));
	await downloadAll(missing, (d, t) => progress('Assets', d, t), 32);

	// logging config
	let logConfig: string | undefined;
	const log = v.logging?.client;
	if (log?.file) {
		logConfig = path.join(assetsDir(), 'log_configs', log.file.id);
		await download({ url: log.file.url, file: logConfig, sha1: log.file.sha1 });
	}

	// natives (old versions only)
	const nativesDir = path.join(versionsDir(), vanillaId, 'natives');
	if (plan.natives.length) {
		await fsp.mkdir(nativesDir, { recursive: true });
		for (const n of plan.natives) {
			new AdmZip(n).getEntries().forEach(e => {
				if (e.isDirectory || e.entryName.startsWith('META-INF')) return;
				const out = path.join(nativesDir, path.basename(e.entryName));
				if (!fs.existsSync(out)) fs.writeFileSync(out, e.getData());
			});
		}
	}

	progress('Fertig', 1, 1);
	return { version: v, java, classpath: [...plan.classpath, clientJar], nativesDir, logConfig };
}

// ---------------------------------------------------------------- launch

export interface LaunchOptions {
	gameDir: string;
	account: { id: string; name: string; mcToken: string };
	memoryMb: number;
	extraJvm: string;
	width: number;
	height: number;
	fullscreen: boolean;
	onLog: (line: string) => void;
	onExit: (code: number | null) => void;
}

export function launch(inst: Installed, o: LaunchOptions): ChildProcess {
	const v = inst.version;
	const vars: Record<string, string> = {
		auth_player_name: o.account.name,
		version_name: v.id,
		game_directory: o.gameDir,
		assets_root: assetsDir(),
		game_assets: assetsDir(),
		assets_index_name: v.assetIndex.id,
		auth_uuid: o.account.id,
		auth_access_token: o.account.mcToken,
		auth_session: o.account.mcToken,
		clientid: '',
		auth_xuid: '',
		user_type: 'msa',
		user_properties: '{}',
		version_type: '3434 Launcher',
		natives_directory: inst.nativesDir,
		launcher_name: '3434-launcher',
		launcher_version: '1.0.0',
		classpath: inst.classpath.join(path.delimiter),
		classpath_separator: path.delimiter,
		library_directory: librariesDir(),
		resolution_width: String(o.width),
		resolution_height: String(o.height),
	};
	const sub = (s: string) => s.replace(/\$\{([^}]+)\}/g, (_, k) => vars[k] ?? '');
	const features = { has_custom_resolution: !o.fullscreen, is_demo_user: false };
	const expand = (args: any[]) => args.flatMap(a => typeof a === 'string' ? [a] : allowed(a.rules, features) ? [a.value].flat() : []).map(sub);

	const jvm: string[] = [`-Xmx${o.memoryMb}M`, `-Xms${Math.min(o.memoryMb, 1024)}M`];
	if (v.arguments?.jvm?.length) jvm.push(...expand(v.arguments.jvm));
	else jvm.push(`-Djava.library.path=${inst.nativesDir}`, '-cp', vars.classpath);
	if (inst.logConfig) jvm.push(sub(v.logging.client.argument.replace('${path}', inst.logConfig)));
	if (o.extraJvm.trim()) jvm.push(...o.extraJvm.trim().split(/\s+/));

	const game = v.arguments?.game?.length ? expand(v.arguments.game) : sub(v.minecraftArguments ?? '').split(' ');
	if (o.fullscreen) game.push('--fullscreen');
	else if (!v.arguments?.game?.length) game.push('--width', vars.resolution_width, '--height', vars.resolution_height);

	fs.mkdirSync(o.gameDir, { recursive: true });
	const child = spawn(inst.java, [...jvm, v.mainClass, ...game], { cwd: o.gameDir, windowsHide: true, detached: false });
	const emit = (l: string) => o.onLog(o.account.mcToken ? l.replaceAll(o.account.mcToken, '<token>') : l);
	const pipe = (s: NodeJS.ReadableStream | null) => {
		let buf = '';
		const xml = new Log4jXml(emit);
		s?.on('data', d => {
			buf += d.toString();
			const lines = buf.split(/\r?\n/);
			buf = lines.pop() ?? '';
			for (const l of lines) xml.line(l);
		});
	};
	pipe(child.stdout); pipe(child.stderr);
	child.on('exit', code => o.onExit(code));
	child.on('error', e => { o.onLog(String(e)); o.onExit(-1); });
	return child;
}

/** Minecraft's log config prints log4j XML events on stdout; turn them back into readable lines. */
class Log4jXml {
	private level = 'INFO';
	private thread = 'main';
	private time = '';
	private cdata: string[] | null = null;
	constructor(private emit: (l: string) => void) {}

	line(l: string) {
		if (this.cdata) {
			const end = l.indexOf(']]>');
			if (end < 0) { this.cdata.push(l); return; }
			this.cdata.push(l.slice(0, end));
			this.flush(this.cdata.join('\n'));
			this.cdata = null;
			return;
		}
		const ev = /<log4j:Event[^>]*timestamp="(\d+)"[^>]*level="(\w+)"[^>]*thread="([^"]*)"/.exec(l);
		if (ev) {
			this.time = new Date(+ev[1]).toTimeString().slice(0, 8);
			this.level = ev[2]; this.thread = ev[3];
			return;
		}
		const start = l.indexOf('<![CDATA[');
		if (start >= 0 && /<log4j:(Message|Throwable)>/.test(l)) {
			const rest = l.slice(start + 9);
			const end = rest.indexOf(']]>');
			if (end >= 0) this.flush(rest.slice(0, end));
			else this.cdata = [rest];
			return;
		}
		if (/^\s*<\/?log4j:/.test(l)) return;
		this.emit(l);
	}

	private flush(msg: string) {
		const head = `[${this.time}] [${this.thread}/${this.level}]: `;
		msg.split('\n').forEach((m, i) => this.emit(i ? m : head + m));
	}
}
