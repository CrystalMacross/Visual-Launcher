import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import AdmZip from 'adm-zip';
import { getJson, download, downloadAll, DownloadItem } from './net';
import { gameDir } from './paths';
import * as instances from './instances';
import { ContentKind, Instance } from './instances';
import type { Loader, Progress } from './game';

// L3434_MODRINTH_API only exists for automated UI tests against a local mock
const API = process.env.L3434_MODRINTH_API || 'https://api.modrinth.com/v2';
export type ProjectType = 'mod' | 'resourcepack' | 'shader' | 'modpack';

export interface SearchParams {
	query: string;
	type: ProjectType;
	gameVersion?: string;
	loader?: string;
	categories?: string[];
	sort?: 'relevance' | 'downloads' | 'follows' | 'newest' | 'updated';
	offset?: number;
	limit?: number;
}

export async function search(p: SearchParams) {
	const facets: string[][] = [[`project_type:${p.type}`]];
	if (p.gameVersion) facets.push([`versions:${p.gameVersion}`]);
	if (p.loader && (p.type === 'mod' || p.type === 'modpack')) facets.push([`categories:${p.loader}`]);
	for (const c of p.categories ?? []) facets.push([`categories:${c}`]);
	const q = new URLSearchParams({
		query: p.query ?? '', facets: JSON.stringify(facets), index: p.sort ?? 'relevance',
		offset: String(p.offset ?? 0), limit: String(p.limit ?? 24),
	});
	return getJson<any>(`${API}/search?${q}`);
}

export const project = (id: string) => getJson<any>(`${API}/project/${encodeURIComponent(id)}`);
export const version = (id: string) => getJson<any>(`${API}/version/${encodeURIComponent(id)}`);
export const categories = () => getJson<any[]>(`${API}/tag/category`);

export async function versions(id: string, loaders?: string[], gameVersions?: string[]) {
	const q = new URLSearchParams();
	if (loaders?.length) q.set('loaders', JSON.stringify(loaders));
	if (gameVersions?.length) q.set('game_versions', JSON.stringify(gameVersions));
	return getJson<any[]>(`${API}/project/${encodeURIComponent(id)}/version?${q}`);
}

const kindFor = (projectType: string): ContentKind =>
	projectType === 'resourcepack' ? 'resourcepacks' : projectType === 'shader' ? 'shaderpacks' : 'mods';

/** Loader names a version must list to fit an instance. */
function loadersFor(inst: Instance, projectType: string): string[] | undefined {
	if (projectType === 'resourcepack') return ['minecraft'];
	if (projectType === 'shader') return undefined;
	if (inst.loader === 'quilt') return ['quilt', 'fabric'];
	if (inst.loader === 'fabric') return ['fabric'];
	return undefined;
}

/** The newest version of a project that fits the instance. */
export async function bestVersion(projectId: string, inst: Instance, projectType: string) {
	const list = await versions(projectId, loadersFor(inst, projectType), [inst.mc]);
	if (!list.length) return null;
	return list.find(v => v.version_type === 'release') ?? list[0];
}

const IRIS = 'YL57xq9U', SODIUM = 'AANobbMI';

/** Installs a project version (and its required dependencies) into an instance. */
export async function installVersion(instId: string, versionId: string, progress: Progress, seen = new Set<string>()): Promise<string[]> {
	const inst = instances.get(instId);
	const v = await version(versionId);
	if (seen.has(v.project_id)) return [];
	seen.add(v.project_id);
	const proj = await project(v.project_id);
	if (proj.project_type === 'modpack') throw new Error('Modpacks werden als eigene Instanz installiert.');
	if (proj.project_type === 'mod' && inst.loader === 'vanilla')
		throw new Error(`"${proj.title}" ist eine Mod. Mods brauchen eine Fabric- oder Quilt-Instanz.`);
	const kind = kindFor(proj.project_type);
	const file = v.files.find((f: any) => f.primary) ?? v.files[0];
	const dir = path.join(gameDir(instId), kind);
	// replace older files of the same project
	const meta = instances.readMeta(instId);
	for (const [key, m] of Object.entries(meta)) {
		if (m.projectId === proj.id && key.startsWith(kind + '/')) {
			const old = key.slice(kind.length + 1);
			for (const f of [old, old + '.disabled']) fs.rmSync(path.join(dir, f), { force: true });
			delete meta[key];
		}
	}
	instances.writeMeta(instId, meta);
	progress(proj.title, 0, 1);
	await download({ url: file.url, file: path.join(dir, file.filename), sha1: file.hashes?.sha1, size: file.size });
	instances.setMeta(instId, kind, file.filename, { projectId: proj.id, versionId: v.id, title: proj.title, icon: proj.icon_url, version: v.version_number });
	const installed = [proj.title];

	// required dependencies
	const deps: any[] = (v.dependencies ?? []).filter((d: any) => d.dependency_type === 'required');
	// shaders need Iris (+ Sodium) on Fabric/Quilt
	if (proj.project_type === 'shader' && inst.loader !== 'vanilla') deps.push({ project_id: IRIS }, { project_id: SODIUM });
	for (const d of deps) {
		try {
			if (d.project_id && hasProject(instId, d.project_id)) continue;
			let depVersion = d.version_id as string | undefined;
			if (!depVersion && d.project_id) {
				const dp = await project(d.project_id);
				depVersion = (await bestVersion(d.project_id, inst, dp.project_type))?.id;
			}
			if (depVersion) installed.push(...await installVersion(instId, depVersion, progress, seen));
		} catch (e) {
			console.warn('dependency failed', d, e);
		}
	}
	progress('Fertig', 1, 1);
	return installed;
}

export function hasProject(instId: string, projectId: string) {
	return Object.values(instances.readMeta(instId)).some(m => m.projectId === projectId);
}

export async function installProject(instId: string, projectId: string, progress: Progress) {
	const inst = instances.get(instId);
	const proj = await project(projectId);
	const best = await bestVersion(projectId, inst, proj.project_type);
	if (!best) throw new Error(`"${proj.title}" hat keine Version für ${inst.loader === 'vanilla' ? '' : inst.loader + ' '}${inst.mc}.`);
	return installVersion(instId, best.id, progress);
}

/** Installs a Modrinth modpack (.mrpack) as a new instance. */
export async function installModpack(versionId: string, progress: Progress): Promise<Instance> {
	const v = await version(versionId);
	const proj = await project(v.project_id);
	const file = v.files.find((f: any) => f.primary) ?? v.files[0];
	const tmp = path.join(os.tmpdir(), `3434-${file.filename}`);
	progress('Modpack wird geladen', 0, 1);
	await download({ url: file.url, file: tmp, sha1: file.hashes?.sha1 });
	const zip = new AdmZip(tmp);
	const index = JSON.parse(zip.readAsText('modrinth.index.json'));
	const deps = index.dependencies ?? {};
	let loader: Loader = 'vanilla', loaderVersion = '';
	if (deps['fabric-loader']) { loader = 'fabric'; loaderVersion = deps['fabric-loader']; }
	else if (deps['quilt-loader']) { loader = 'quilt'; loaderVersion = deps['quilt-loader']; }
	else if (deps.forge || deps.neoforge) throw new Error('Forge- und NeoForge-Modpacks werden (noch) nicht unterstützt. Bitte wähle ein Fabric- oder Quilt-Modpack.');

	const inst = await instances.create(`${proj.title}`, deps.minecraft, loader, loaderVersion,
		{ icon: proj.icon_url, source: { projectId: proj.id, versionId: v.id } });
	const dir = gameDir(inst.id);
	const items: DownloadItem[] = [];
	for (const f of index.files ?? []) {
		if (f.env?.client === 'unsupported') continue;
		const target = path.resolve(dir, f.path);
		if (!target.startsWith(path.resolve(dir) + path.sep)) continue; // path traversal guard
		items.push({ url: f.downloads[0], file: target, sha1: f.hashes?.sha1, size: f.fileSize });
	}
	await downloadAll(items, (d, t) => progress('Modpack-Dateien', d, t), 12);
	// overrides
	for (const prefix of ['overrides/', 'client-overrides/']) {
		for (const e of zip.getEntries()) {
			if (e.isDirectory || !e.entryName.startsWith(prefix)) continue;
			const target = path.resolve(dir, e.entryName.slice(prefix.length));
			if (!target.startsWith(path.resolve(dir) + path.sep)) continue;
			await fsp.mkdir(path.dirname(target), { recursive: true });
			await fsp.writeFile(target, e.getData());
		}
	}
	await fsp.rm(tmp, { force: true });
	progress('Fertig', 1, 1);
	return inst;
}
