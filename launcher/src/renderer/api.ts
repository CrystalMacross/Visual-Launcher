export type Loader = 'vanilla' | 'fabric' | 'quilt';
export type ContentKind = 'mods' | 'resourcepacks' | 'shaderpacks';
export type ProjectType = 'mod' | 'resourcepack' | 'shader' | 'modpack';

export interface Instance {
	id: string; name: string; mc: string; loader: Loader; loaderVersion: string; icon?: string; builtin?: boolean;
	created: string; lastPlayed?: string; playTimeMs?: number; running?: boolean;
}
export interface Account { id: string; name: string; skinUrl?: string; slim?: boolean; active: boolean; }
export interface Settings {
	memoryMb: number; javaArgs: string; width: number; height: number; fullscreen: boolean;
	afterLaunch: 'keep' | 'minimize'; discordRpc: boolean; showSnapshots: boolean; azureClientId: string;
}
export interface ContentEntry { file: string; enabled: boolean; size: number; projectId?: string; title?: string; icon?: string; version?: string; }
export interface AppInfo { version: string; legalVersion: string; msConfigured: boolean; discordConfigured: boolean; mcVersion: string; totalMemMb: number; }
export interface Task { id: string; label: string; done: number; total: number; }

declare global {
	interface Window {
		launcher: {
			invoke(ch: string, ...args: unknown[]): Promise<{ ok: boolean; value?: any; error?: string }>;
			onTask(fn: (t: Task) => void): () => void;
			onLog(fn: (l: { id: string; line: string }) => void): () => void;
			onInstance(fn: (e: { id: string; running: boolean; code?: number }) => void): () => void;
			onWindow(fn: (e: { maximized: boolean }) => void): () => void;
		};
	}
}

export async function call<T = any>(ch: string, ...args: unknown[]): Promise<T> {
	const r = await window.launcher.invoke(ch, ...args);
	if (!r.ok) throw new Error(r.error ?? 'Unbekannter Fehler');
	return r.value as T;
}

export const fmt = {
	num(n: number) {
		if (n >= 1e9) return (n / 1e9).toFixed(1).replace('.0', '') + ' Mrd.';
		if (n >= 1e6) return (n / 1e6).toFixed(1).replace('.0', '') + ' Mio.';
		if (n >= 1e3) return (n / 1e3).toFixed(1).replace('.0', '') + 'k';
		return String(n);
	},
	time(ms = 0) {
		const h = Math.floor(ms / 3_600_000), m = Math.floor(ms / 60_000) % 60;
		return h ? `${h} Std. ${m} Min.` : `${m} Min.`;
	},
	ago(iso?: string) {
		if (!iso) return 'Noch nie gespielt';
		const d = (Date.now() - new Date(iso).getTime()) / 1000;
		if (d < 60) return 'Gerade eben';
		if (d < 3600) return `vor ${Math.floor(d / 60)} Min.`;
		if (d < 86400) return `vor ${Math.floor(d / 3600)} Std.`;
		return `vor ${Math.floor(d / 86400)} Tagen`;
	},
	size(b: number) { return b > 1e6 ? (b / 1e6).toFixed(1) + ' MB' : Math.max(1, Math.round(b / 1e3)) + ' KB'; },
	loader(l: Loader) { return l === 'vanilla' ? 'Vanilla' : l === 'fabric' ? 'Fabric' : 'Quilt'; },
};
