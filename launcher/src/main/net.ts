import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import { config } from './config';

const UA = { 'User-Agent': config.userAgent };

export async function getJson<T = any>(url: string, init: RequestInit = {}, tries = 3): Promise<T> {
	let last: unknown;
	for (let i = 0; i < tries; i++) {
		try {
			const res = await fetch(url, { ...init, headers: { ...UA, ...(init.headers as any) } });
			if (!res.ok) throw new HttpError(res.status, `${res.status} ${res.statusText} (${new URL(url).host})`, await res.text().catch(() => ''));
			return (await res.json()) as T;
		} catch (e) {
			last = e;
			if (e instanceof HttpError && e.status >= 400 && e.status < 500 && e.status !== 429) throw e;
			await sleep(400 * (i + 1));
		}
	}
	throw last;
}

export class HttpError extends Error {
	constructor(public status: number, message: string, public body = '') { super(message); }
}

export const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));

export async function sha1File(file: string): Promise<string | null> {
	try {
		const h = crypto.createHash('sha1');
		await new Promise<void>((res, rej) => fs.createReadStream(file).on('data', d => h.update(d)).on('end', () => res()).on('error', rej));
		return h.digest('hex');
	} catch { return null; }
}

export interface DownloadItem { url: string; file: string; sha1?: string; size?: number; }

/** Downloads one file to a temp name, verifies the hash, then moves it into place. Skips files that are already valid. */
export async function download(item: DownloadItem, tries = 4): Promise<void> {
	if (fs.existsSync(item.file)) {
		if (!item.sha1) return;
		if ((await sha1File(item.file)) === item.sha1) return;
	}
	await fsp.mkdir(path.dirname(item.file), { recursive: true });
	const tmp = item.file + '.part';
	let last: unknown;
	for (let i = 0; i < tries; i++) {
		try {
			const res = await fetch(item.url, { headers: UA });
			if (!res.ok || !res.body) throw new Error(`${res.status} ${item.url}`);
			const buf = Buffer.from(await res.arrayBuffer());
			if (item.sha1) {
				const got = crypto.createHash('sha1').update(buf).digest('hex');
				if (got !== item.sha1) throw new Error(`Checksum mismatch for ${path.basename(item.file)}`);
			}
			await fsp.writeFile(tmp, buf);
			await fsp.rename(tmp, item.file);
			return;
		} catch (e) {
			last = e;
			await sleep(500 * (i + 1));
		}
	}
	throw last;
}

/** Runs downloads with limited parallelism and reports progress. */
export async function downloadAll(items: DownloadItem[], onProgress?: (done: number, total: number) => void, parallel = 16) {
	let next = 0, done = 0;
	const total = items.length;
	onProgress?.(0, total);
	const worker = async () => {
		while (next < items.length) {
			const it = items[next++];
			await download(it);
			onProgress?.(++done, total);
		}
	};
	await Promise.all(Array.from({ length: Math.min(parallel, items.length) }, worker));
}
