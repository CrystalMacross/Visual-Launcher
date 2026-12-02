import net from 'node:net';
import path from 'node:path';
import crypto from 'node:crypto';
import { config } from './config';

/**
 * Minimal Discord Rich Presence over Discord's local IPC pipe. Nothing is sent
 * over the internet by the launcher itself; the local Discord app shows the
 * status. Only active when the user opted in (settings.discordRpc).
 */

export interface Activity {
	details?: string;
	state?: string;
	startTimestamp?: number;
	largeImageKey?: string;
	largeImageText?: string;
	smallImageKey?: string;
	smallImageText?: string;
}

let sock: net.Socket | null = null;
let ready = false;
let enabled = false;
let current: Activity | null = null;
let retry: NodeJS.Timeout | null = null;

function pipePath(i: number) {
	if (process.platform === 'win32') return `\\\\?\\pipe\\discord-ipc-${i}`;
	const base = process.env.XDG_RUNTIME_DIR || process.env.TMPDIR || process.env.TMP || '/tmp';
	return path.join(base, `discord-ipc-${i}`);
}

function send(op: number, payload: unknown) {
	if (!sock) return;
	const body = Buffer.from(JSON.stringify(payload));
	const head = Buffer.alloc(8);
	head.writeInt32LE(op, 0);
	head.writeInt32LE(body.length, 4);
	sock.write(Buffer.concat([head, body]));
}

function connect(i = 0) {
	if (!enabled || sock || !config.discordClientId) return;
	if (i > 9) { schedule(); return; }
	const s = net.createConnection(pipePath(i));
	s.once('error', () => { s.destroy(); connect(i + 1); });
	s.once('connect', () => {
		sock = s;
		s.removeAllListeners('error');
		s.on('error', () => drop());
		s.on('close', () => drop());
		send(0, { v: 1, client_id: config.discordClientId });
		s.on('data', d => {
			// first message after the handshake is READY
			if (!ready && d.length > 8) { ready = true; push(); }
		});
	});
}

function drop() {
	sock?.destroy();
	sock = null;
	ready = false;
	schedule();
}

function schedule() {
	if (!enabled || retry) return;
	retry = setTimeout(() => { retry = null; connect(); }, 15_000);
}

function push() {
	if (!ready) return;
	send(1, {
		cmd: 'SET_ACTIVITY', nonce: crypto.randomUUID(),
		args: {
			pid: process.pid,
			activity: current ? {
				details: current.details, state: current.state,
				timestamps: current.startTimestamp ? { start: current.startTimestamp } : undefined,
				assets: {
					large_image: current.largeImageKey ?? 'logo', large_text: current.largeImageText ?? '3434 Client',
					small_image: current.smallImageKey, small_text: current.smallImageText,
				},
				instance: false,
			} : null,
		},
	});
}

export const discord = {
	available: () => !!config.discordClientId,
	setEnabled(on: boolean) {
		enabled = on && !!config.discordClientId;
		if (enabled) connect();
		else {
			if (retry) clearTimeout(retry);
			retry = null;
			if (sock) { current = null; push(); sock.end(); }
			sock = null; ready = false;
		}
	},
	set(a: Activity | null) { current = a; push(); },
};
