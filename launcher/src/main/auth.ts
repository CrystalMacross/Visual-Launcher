import { BrowserWindow, session } from 'electron';
import crypto from 'node:crypto';
import { config } from './config';
import { getJson, HttpError } from './net';
import { secureStore, settings } from './store';

/**
 * Microsoft account login for Minecraft: Microsoft OAuth (auth code + PKCE)
 * → Xbox Live → XSTS → Minecraft services. Tokens never leave this computer
 * except towards Microsoft/Xbox/Mojang, and are stored encrypted.
 */

const AUTHORIZE = 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize';
const TOKEN = 'https://login.microsoftonline.com/consumers/oauth2/v2.0/token';
const REDIRECT = 'https://login.microsoftonline.com/common/oauth2/nativeclient';
const SCOPE = 'XboxLive.signin offline_access';

export interface Account {
	id: string;          // Minecraft UUID (no dashes)
	name: string;
	skinUrl?: string;
	slim?: boolean;
	msRefresh: string;
	mcToken: string;
	mcExpires: number;   // epoch ms
}

export interface PublicAccount { id: string; name: string; skinUrl?: string; slim?: boolean; active: boolean; }

interface AccountFile { active?: string; accounts: Account[]; }

const FILE = 'accounts.dat';
const load = (): AccountFile => secureStore.read<AccountFile>(FILE, { accounts: [] });
const save = (f: AccountFile) => secureStore.write(FILE, f);

export function listAccounts(): PublicAccount[] {
	const f = load();
	return f.accounts.map(a => ({ id: a.id, name: a.name, skinUrl: a.skinUrl, slim: a.slim, active: a.id === f.active }));
}

export function setActive(id: string) {
	const f = load();
	if (f.accounts.some(a => a.id === id)) { f.active = id; save(f); }
}

export function removeAccount(id: string) {
	const f = load();
	f.accounts = f.accounts.filter(a => a.id !== id);
	if (f.active === id) f.active = f.accounts[0]?.id;
	save(f);
}

export function removeAllAccounts() { save({ accounts: [] }); }

export class LoginError extends Error {}

const GUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** The Azure app ID: entered in the launcher settings, or built in via app.config.json. */
export function clientId(): string {
	const own = settings.get().azureClientId;
	return GUID.test(own) ? own : config.microsoftClientId;
}

export const isValidClientId = (id: string) => GUID.test(id.trim());

function requireClientId(): string {
	const id = clientId();
	if (!id) throw new LoginError('Microsoft-Login ist noch nicht eingerichtet. Trage unter Einstellungen → Konten die Azure-Client-ID ein.');
	return id;
}

const b64url = (b: Buffer) => b.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

/** Opens the Microsoft sign-in page and resolves with the authorization code. */
function interactiveCode(parent: BrowserWindow | null, challenge: string): Promise<string> {
	return new Promise((resolve, reject) => {
		const state = b64url(crypto.randomBytes(16));
		const url = new URL(AUTHORIZE);
		url.search = new URLSearchParams({
			client_id: clientId(), response_type: 'code', redirect_uri: REDIRECT, scope: SCOPE,
			prompt: 'select_account', code_challenge: challenge, code_challenge_method: 'S256', state,
		}).toString();
		// a fresh in-memory session: no Microsoft cookies are kept on disk
		const ses = session.fromPartition(`msauth-${Date.now()}`, { cache: false });
		const win = new BrowserWindow({
			width: 520, height: 680, parent: parent ?? undefined, modal: !!parent, title: 'Mit Microsoft anmelden',
			autoHideMenuBar: true, backgroundColor: '#0b0d10', webPreferences: { session: ses, sandbox: true, contextIsolation: true },
		});
		let done = false;
		const check = (target: string) => {
			if (!target.startsWith(REDIRECT)) return;
			const u = new URL(target);
			done = true;
			win.close();
			if (u.searchParams.get('state') !== state) return reject(new LoginError('Ungültige Antwort von Microsoft.'));
			const code = u.searchParams.get('code');
			if (code) resolve(code);
			else reject(new LoginError(describeOAuthError(u.searchParams.get('error'), u.searchParams.get('error_description'))));
		};
		win.webContents.on('will-redirect', (_e, t) => check(t));
		win.webContents.on('will-navigate', (_e, t) => check(t));
		win.webContents.on('did-navigate', (_e, t) => check(t));
		win.on('closed', () => { if (!done) reject(new LoginError('Anmeldung abgebrochen.')); });
		win.loadURL(url.toString());
	});
}

function describeOAuthError(code: string | null, text: string | null): string {
	const t = text ?? '';
	if (/AADSTS700016/.test(t)) return 'Microsoft kennt diese Azure-Client-ID nicht. Prüfe die ID unter Einstellungen → Konten.';
	if (/AADSTS50011/.test(t)) return 'Die Umleitungs-URI der Azure-App stimmt nicht. Trage dort "https://login.microsoftonline.com/common/oauth2/nativeclient" als Öffentlicher Client/nativ ein.';
	if (/AADSTS50020|AADSTS9002331|unauthorized_client/.test(t + code)) return 'Die Azure-App muss "Nur persönliche Microsoft-Konten" erlauben.';
	if (code === 'access_denied') return 'Anmeldung abgebrochen.';
	return t.split('\r')[0] || 'Anmeldung abgebrochen.';
}

async function msToken(params: Record<string, string>) {
	const body = new URLSearchParams({ client_id: clientId(), redirect_uri: REDIRECT, scope: SCOPE, ...params });
	try {
		return await getJson<{ access_token: string; refresh_token: string }>(TOKEN, {
			method: 'POST', body, headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
		});
	} catch (e) {
		if (e instanceof HttpError && e.status === 400 && /AADSTS7000218/.test(e.body))
			throw new LoginError('In der Azure-App muss unter Authentifizierung "Öffentliche Clientflows zulassen" auf Ja stehen.');
		if (e instanceof HttpError && e.status === 400 && params.grant_type === 'authorization_code') {
			let d = ''; try { d = JSON.parse(e.body).error_description ?? ''; } catch {}
			throw new LoginError(describeOAuthError(null, d));
		}
		throw e;
	}
}

const XERR: Record<string, string> = {
	'2148916233': 'Dieses Microsoft-Konto hat noch kein Xbox-Profil. Melde dich einmal auf xbox.com an und versuche es erneut.',
	'2148916235': 'Xbox Live ist in deinem Land nicht verfügbar.',
	'2148916236': 'Für dieses Konto ist eine Altersverifizierung bei Xbox nötig.',
	'2148916237': 'Für dieses Konto ist eine Altersverifizierung bei Xbox nötig.',
	'2148916238': 'Dieses Konto gehört zu einem Kind und muss erst von einem Erwachsenen zu einer Microsoft-Familie hinzugefügt werden.',
};

async function minecraftFromMs(msAccess: string) {
	const json = { 'Content-Type': 'application/json', Accept: 'application/json' };
	const xbl = await getJson<any>('https://user.auth.xboxlive.com/user/authenticate', {
		method: 'POST', headers: json,
		body: JSON.stringify({ Properties: { AuthMethod: 'RPS', SiteName: 'user.auth.xboxlive.com', RpsTicket: `d=${msAccess}` },
			RelyingParty: 'http://auth.xboxlive.com', TokenType: 'JWT' }),
	});
	let xsts: any;
	try {
		xsts = await getJson<any>('https://xsts.auth.xboxlive.com/xsts/authorize', {
			method: 'POST', headers: json,
			body: JSON.stringify({ Properties: { SandboxId: 'RETAIL', UserTokens: [xbl.Token] },
				RelyingParty: 'rp://api.minecraftservices.com/', TokenType: 'JWT' }),
		});
	} catch (e) {
		if (e instanceof HttpError && e.status === 401) {
			const code = String(JSON.parse(e.body || '{}').XErr ?? '');
			throw new LoginError(XERR[code] ?? `Xbox-Anmeldung fehlgeschlagen (${code || 401}).`);
		}
		throw e;
	}
	const uhs = xsts.DisplayClaims.xui[0].uhs;
	let mc: { access_token: string; expires_in: number };
	try {
		mc = await getJson('https://api.minecraftservices.com/authentication/login_with_xbox', {
			method: 'POST', headers: json, body: JSON.stringify({ identityToken: `XBL3.0 x=${uhs};${xsts.Token}` }),
		});
	} catch (e) {
		if (e instanceof HttpError && e.status === 403)
			throw new LoginError('Mojang hat die Anmeldung abgelehnt: Die Azure-App muss für die Minecraft-API freigeschaltet sein (siehe README).');
		throw e;
	}
	let profile: any;
	try {
		profile = await getJson('https://api.minecraftservices.com/minecraft/profile', { headers: { Authorization: `Bearer ${mc.access_token}` } });
	} catch (e) {
		if (e instanceof HttpError && e.status === 404) throw new LoginError('Auf diesem Konto ist kein Minecraft: Java Edition gekauft.');
		throw e;
	}
	const skin = (profile.skins ?? []).find((s: any) => s.state === 'ACTIVE');
	return {
		id: profile.id as string, name: profile.name as string,
		skinUrl: skin?.url as string | undefined, slim: skin?.variant === 'SLIM',
		mcToken: mc.access_token, mcExpires: Date.now() + (mc.expires_in - 60) * 1000,
	};
}

export async function login(parent: BrowserWindow | null): Promise<PublicAccount> {
	requireClientId();
	const verifier = b64url(crypto.randomBytes(32));
	const challenge = b64url(crypto.createHash('sha256').update(verifier).digest());
	const code = await interactiveCode(parent, challenge);
	const ms = await msToken({ grant_type: 'authorization_code', code, code_verifier: verifier });
	const mc = await minecraftFromMs(ms.access_token);
	const f = load();
	const acc: Account = { ...mc, msRefresh: ms.refresh_token };
	f.accounts = [acc, ...f.accounts.filter(a => a.id !== acc.id)];
	f.active = acc.id;
	save(f);
	return { id: acc.id, name: acc.name, skinUrl: acc.skinUrl, slim: acc.slim, active: true };
}

/** Returns the active account with a valid Minecraft token, refreshing it silently if needed. */
export async function activeSession(): Promise<Account> {
	const f = load();
	const acc = f.accounts.find(a => a.id === f.active) ?? f.accounts[0];
	if (!acc) throw new LoginError('Bitte melde dich zuerst mit deinem Microsoft-Konto an.');
	if (acc.mcExpires > Date.now()) return acc;
	requireClientId();
	let ms;
	try {
		ms = await msToken({ grant_type: 'refresh_token', refresh_token: acc.msRefresh });
	} catch (e) {
		if (e instanceof HttpError && e.status === 400) throw new LoginError(`Die Anmeldung von ${acc.name} ist abgelaufen. Bitte melde dich neu an.`);
		throw e;
	}
	const mc = await minecraftFromMs(ms.access_token);
	Object.assign(acc, mc, { msRefresh: ms.refresh_token });
	save(f);
	return acc;
}
