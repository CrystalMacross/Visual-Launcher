import fs from 'node:fs';
import { safeStorage } from 'electron';
import { dataFile } from './paths';

export interface Settings {
	memoryMb: number;
	javaArgs: string;
	width: number;
	height: number;
	fullscreen: boolean;
	afterLaunch: 'keep' | 'minimize';
	discordRpc: boolean;
	showSnapshots: boolean;
	/** Azure app (client) ID entered in the launcher; overrides app.config.json when set. */
	azureClientId: string;
}

export interface Consent {
	/** Version of the legal documents the user accepted. */
	version: string;
	acceptedAt: string;
}

export const LEGAL_VERSION = '1.0';

const defaults: Settings = {
	memoryMb: 4096,
	javaArgs: '',
	width: 1280,
	height: 720,
	fullscreen: false,
	afterLaunch: 'minimize',
	discordRpc: false, // opt-in only (GDPR: consent before any data reaches Discord)
	showSnapshots: false,
	azureClientId: '',
};

function readJson<T>(name: string, fallback: T): T {
	try { return { ...fallback, ...JSON.parse(fs.readFileSync(dataFile(name), 'utf8')) }; } catch { return fallback; }
}

function writeJson(name: string, value: unknown) {
	fs.mkdirSync(dataFile(''), { recursive: true });
	fs.writeFileSync(dataFile(name), JSON.stringify(value, null, 2));
}

export const settings = {
	get: (): Settings => readJson('settings.json', defaults),
	set(patch: Partial<Settings>): Settings {
		const next = { ...settings.get(), ...patch };
		next.memoryMb = Math.max(1024, Math.min(32768, Math.round(next.memoryMb)));
		next.azureClientId = String(next.azureClientId ?? '').trim();
		writeJson('settings.json', next);
		return next;
	},
};

export const consent = {
	get(): Consent | null {
		const c = readJson<Consent | null>('consent.json', null as any);
		return c && c.version === LEGAL_VERSION ? c : null;
	},
	accept(): Consent {
		const c = { version: LEGAL_VERSION, acceptedAt: new Date().toISOString() };
		writeJson('consent.json', c);
		return c;
	},
	revoke() { try { fs.unlinkSync(dataFile('consent.json')); } catch {} },
};

/** Secrets (tokens) are encrypted with the OS key store (DPAPI on Windows) whenever available. */
export const secureStore = {
	read<T>(name: string, fallback: T): T {
		try {
			const raw = fs.readFileSync(dataFile(name));
			const text = safeStorage.isEncryptionAvailable() && raw[0] !== 0x7b /* { */ && raw[0] !== 0x5b /* [ */
				? safeStorage.decryptString(raw) : raw.toString('utf8');
			return JSON.parse(text);
		} catch { return fallback; }
	},
	write(name: string, value: unknown) {
		fs.mkdirSync(dataFile(''), { recursive: true });
		const text = JSON.stringify(value);
		fs.writeFileSync(dataFile(name), safeStorage.isEncryptionAvailable() ? safeStorage.encryptString(text) : text);
	},
};
