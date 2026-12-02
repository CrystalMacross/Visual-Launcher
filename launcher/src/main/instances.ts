import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import { instancesDir, instanceDir, gameDir, resource } from './paths';
import { Loader, latestLoader } from './game';
import { config } from './config';

export const BUILTIN_ID = '3434-client';

export interface Instance {
	id: string;
	name: string;
	mc: string;
	loader: Loader;
	loaderVersion: string;
	icon?: string;          // URL or data URI
	builtin?: boolean;
	created: string;
	lastPlayed?: string;
	playTimeMs?: number;
	source?: { projectId: string; versionId: string };   // modpack origin
}

export type ContentKind = 'mods' | 'resourcepacks' | 'shaderpacks';

export interface ContentMeta { projectId?: string; versionId?: string; title?: string; icon?: string; version?: string; }
export interface ContentEntry extends ContentMeta { file: string; enabled: boolean; size: number; }

const instFile = (id: string) => path.join(instanceDir(id), 'instance.json');
const metaFile = (id: string) => path.join(instanceDir(id), 'content.json');

export function list(): Instance[] {
	ensureBuiltin();
	const out: Instance[] = [];
	for (const id of fs.existsSync(instancesDir()) ? fs.readdirSync(instancesDir()) : []) {
		try { out.push(JSON.parse(fs.readFileSync(instFile(id), 'utf8'))); } catch {}
	}
	return out.sort((a, b) => (b.builtin ? 1 : 0) - (a.builtin ? 1 : 0) || (b.lastPlayed ?? b.created).localeCompare(a.lastPlayed ?? a.created));
}

export function get(id: string): Instance {
	ensureBuiltin();
	const i = JSON.parse(fs.readFileSync(instFile(id), 'utf8'));
	return i;
}

export function save(i: Instance) {
	fs.mkdirSync(instanceDir(i.id), { recursive: true });
	fs.writeFileSync(instFile(i.id), JSON.stringify(i, null, 2));
}

export function update(id: string, patch: Partial<Instance>): Instance {
	const i = { ...get(id), ...patch, id };
	save(i);
	return i;
}

function slug(name: string) {
	const s = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 32) || 'instanz';
	return `${s}-${crypto.randomBytes(3).toString('hex')}`;
}

export async function create(name: string, mc: string, loader: Loader, loaderVersion?: string, extra: Partial<Instance> = {}): Promise<Instance> {
	const i: Instance = {
		id: slug(name), name: name.trim() || `Minecraft ${mc}`, mc, loader,
		loaderVersion: loader === 'vanilla' ? '' : loaderVersion || await latestLoader(loader, mc),
		created: new Date().toISOString(), ...extra,
	};
	save(i);
	fs.mkdirSync(gameDir(i.id), { recursive: true });
	return i;
}

export async function remove(id: string) {
	if (id === BUILTIN_ID) throw new Error('Der 3434 Client kann nicht gelöscht werden.');
	await fsp.rm(instanceDir(id), { recursive: true, force: true });
}

/** The 3434 Client instance always exists. */
export function ensureBuiltin() {
	if (fs.existsSync(instFile(BUILTIN_ID))) return;
	save({
		id: BUILTIN_ID, name: '3434 Client', mc: config.minecraftVersion, loader: 'fabric', loaderVersion: '',
		builtin: true, created: new Date(0).toISOString(),
	});
}

// ---------------------------------------------------------------- content (mods, packs, shaders)

export function readMeta(id: string): Record<string, ContentMeta> {
	try { return JSON.parse(fs.readFileSync(metaFile(id), 'utf8')); } catch { return {}; }
}
export function writeMeta(id: string, meta: Record<string, ContentMeta>) {
	fs.mkdirSync(instanceDir(id), { recursive: true });
	fs.writeFileSync(metaFile(id), JSON.stringify(meta, null, 2));
}
const metaKey = (kind: ContentKind, file: string) => `${kind}/${file.replace(/\.disabled$/, '')}`;

export function setMeta(id: string, kind: ContentKind, file: string, m: ContentMeta) {
	const meta = readMeta(id);
	meta[metaKey(kind, file)] = m;
	writeMeta(id, meta);
}

export function content(id: string, kind: ContentKind): ContentEntry[] {
	const dir = path.join(gameDir(id), kind);
	if (!fs.existsSync(dir)) return [];
	const meta = readMeta(id);
	return fs.readdirSync(dir, { withFileTypes: true })
		.filter(d => d.isFile() && /\.(jar|zip|disabled)$/i.test(d.name))
		.map(d => {
			const st = fs.statSync(path.join(dir, d.name));
			return { file: d.name, enabled: !d.name.endsWith('.disabled'), size: st.size, ...meta[metaKey(kind, d.name)] };
		})
		.sort((a, b) => (a.title ?? a.file).localeCompare(b.title ?? b.file));
}

export function toggleContent(id: string, kind: ContentKind, file: string, enabled: boolean) {
	const dir = path.join(gameDir(id), kind);
	const base = file.replace(/\.disabled$/, '');
	const from = path.join(dir, file), to = path.join(dir, enabled ? base : base + '.disabled');
	if (from !== to) fs.renameSync(from, to);
}

export function removeContent(id: string, kind: ContentKind, file: string) {
	fs.rmSync(path.join(gameDir(id), kind, file), { force: true });
	const meta = readMeta(id);
	delete meta[metaKey(kind, file)];
	writeMeta(id, meta);
}

/** Copies the bundled 3434 Client jar into the built-in instance (updates it when the launcher updates). */
export function syncClientJar() {
	const src = resource('3434-client.jar');
	const dir = path.join(gameDir(BUILTIN_ID), 'mods');
	fs.mkdirSync(dir, { recursive: true });
	const dst = path.join(dir, '3434-client.jar');
	const disabled = dst + '.disabled';
	if (fs.existsSync(disabled)) fs.rmSync(disabled);
	if (!fs.existsSync(dst) || fs.statSync(dst).size !== fs.statSync(src).size || !fs.readFileSync(dst).equals(fs.readFileSync(src)))
		fs.copyFileSync(src, dst);
	setMeta(BUILTIN_ID, 'mods', '3434-client.jar', { title: '3434 Client', version: '1.0.0' });
}
