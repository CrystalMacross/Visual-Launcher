import React, { useEffect, useState } from 'react';
import { Gamepad2, Users, MessageCircle, ShieldCheck, Scale, Info, Trash2, Download, FileText, LogIn, Eye, AlertTriangle } from 'lucide-react';
import { call } from '../api';
import { useApp } from '../App';
import { Head, Markdown, Modal, Toggle, useToast } from '../ui';
import logo from '../logo.png';

export type LegalDoc = 'terms-of-use' | 'terms-of-service' | 'privacy';
export const LEGAL_TITLES: Record<LegalDoc, string> = {
	'terms-of-use': 'Nutzungsbedingungen', 'terms-of-service': 'Terms of Service', privacy: 'Datenschutzerklärung',
};

export function LegalModal({ doc, onClose }: { doc: LegalDoc; onClose: () => void }) {
	const [text, setText] = useState('');
	useEffect(() => { call<string>('app:legal', doc).then(setText); }, [doc]);
	return <Modal title={LEGAL_TITLES[doc]} icon={<FileText size={22} color="var(--accent)" />} onClose={onClose}><Markdown text={text} /></Modal>;
}

const SECTIONS = [
	{ id: 'game', label: 'Spiel', icon: <Gamepad2 size={16} /> },
	{ id: 'accounts', label: 'Konten', icon: <Users size={16} /> },
	{ id: 'discord', label: 'Discord', icon: <MessageCircle size={16} /> },
	{ id: 'privacy', label: 'Datenschutz', icon: <ShieldCheck size={16} /> },
	{ id: 'legal', label: 'Rechtliches', icon: <Scale size={16} /> },
	{ id: 'about', label: 'Über', icon: <Info size={16} /> },
];

export function SettingsPage({ section }: { section?: string }) {
	const [sec, setSec] = useState(section ?? 'game');
	return (
		<div className="page">
			<div className="page-head"><div><h1>Einstellungen</h1><p>Spiel, Konten, Datenschutz und mehr.</p></div></div>
			<div className="settings">
				<nav className="settings-nav">
					{SECTIONS.map(s => <button key={s.id} className={`nav-item ${sec === s.id ? 'active' : ''}`} onClick={() => setSec(s.id)}>{s.icon}{s.label}</button>)}
				</nav>
				<div>
					{sec === 'game' && <GameSettings />}
					{sec === 'accounts' && <Accounts />}
					{sec === 'discord' && <Discord />}
					{sec === 'privacy' && <Privacy />}
					{sec === 'legal' && <Legal />}
					{sec === 'about' && <About />}
				</div>
			</div>
		</div>
	);
}

function GameSettings() {
	const { settings: s, setSettings, info } = useApp();
	const [mem, setMem] = useState(s?.memoryMb ?? 4096);
	const [args, setArgs] = useState(s?.javaArgs ?? '');
	if (!s) return null;
	const maxMem = Math.max(2048, Math.min(32768, Math.floor((info?.totalMemMb ?? 8192) * 0.75 / 512) * 512));
	return (
		<>
			<div className="setting-group">
				<h3>Leistung</h3>
				<div className="card">
					<div className="setting">
						<div className="txt"><b>Arbeitsspeicher (RAM)</b><span>Für den 3434 Client reichen 3–4 GB. Große Modpacks brauchen mehr.</span></div>
						<input className="range" type="range" min={1024} max={maxMem} step={512} value={mem} onChange={e => setMem(+e.target.value)} onMouseUp={() => setSettings({ memoryMb: mem })} onKeyUp={() => setSettings({ memoryMb: mem })} />
						<b className="mono" style={{ width: 70, textAlign: 'right' }}>{(mem / 1024).toFixed(1)} GB</b>
					</div>
					<div className="setting">
						<div className="txt"><b>Java-Argumente</b><span>Zusätzliche JVM-Argumente. Leer lassen, wenn du unsicher bist.</span></div>
						<input className="input mono" style={{ width: 300 }} placeholder="-XX:+UseZGC" value={args} onChange={e => setArgs(e.target.value)} onBlur={() => setSettings({ javaArgs: args })} />
					</div>
				</div>
			</div>
			<div className="setting-group">
				<h3>Fenster</h3>
				<div className="card">
					<div className="setting">
						<div className="txt"><b>Vollbild</b><span>Startet Minecraft im Vollbildmodus.</span></div>
						<Toggle on={s.fullscreen} onChange={v => setSettings({ fullscreen: v })} />
					</div>
					<div className="setting">
						<div className="txt"><b>Fenstergröße</b><span>Breite × Höhe beim Start im Fenstermodus.</span></div>
						<input className="input mono" style={{ width: 90 }} type="number" defaultValue={s.width} disabled={s.fullscreen} onBlur={e => setSettings({ width: Math.max(640, +e.target.value || 1280) })} />
						<span className="faint">×</span>
						<input className="input mono" style={{ width: 90 }} type="number" defaultValue={s.height} disabled={s.fullscreen} onBlur={e => setSettings({ height: Math.max(360, +e.target.value || 720) })} />
					</div>
					<div className="setting">
						<div className="txt"><b>Nach dem Start</b><span>Was der Launcher macht, wenn das Spiel startet.</span></div>
						<div className="seg" style={{ width: 260 }}>
							<button className={s.afterLaunch === 'minimize' ? 'on' : ''} onClick={() => setSettings({ afterLaunch: 'minimize' })}>Minimieren</button>
							<button className={s.afterLaunch === 'keep' ? 'on' : ''} onClick={() => setSettings({ afterLaunch: 'keep' })}>Offen lassen</button>
						</div>
					</div>
					<div className="setting">
						<div className="txt"><b>Snapshots anzeigen</b><span>Zeigt auch Vorab-Versionen von Minecraft zur Auswahl.</span></div>
						<Toggle on={s.showSnapshots} onChange={v => setSettings({ showSnapshots: v })} />
					</div>
				</div>
			</div>
		</>
	);
}

const AZURE_REDIRECT = 'https://login.microsoftonline.com/common/oauth2/nativeclient';

function AzureSetup() {
	const { settings: s, info, reloadInfo, setSettings } = useApp();
	const toast = useToast();
	const [id, setId] = useState(s?.azureClientId ?? '');
	const [busy, setBusy] = useState(false);
	const valid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id.trim());
	const save = async (value: string) => {
		setBusy(true);
		try {
			await call('settings:setAzureClientId', value);
			await setSettings({});
			await reloadInfo();
			toast('ok', value ? 'Azure-Client-ID gespeichert. Du kannst dich jetzt anmelden.' : 'Azure-Client-ID entfernt.');
		} catch (e: any) { toast('err', e.message); }
		setBusy(false);
	};
	const steps = [
		<>Öffne das <a href="https://portal.azure.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade" target="_blank" rel="noreferrer">Azure-Portal → App-Registrierungen</a> und klicke auf <b>Neue Registrierung</b>.</>,
		<>Name <b>3434 Launcher</b>, Kontotyp <b>Nur persönliche Microsoft-Konten</b>.</>,
		<>Umleitungs-URI: <b>Öffentlicher Client/nativ</b> mit <span className="mono" style={{ userSelect: 'all' }}>{AZURE_REDIRECT}</span></>,
		<>Unter <b>Authentifizierung</b> „Öffentliche Clientflows zulassen“ auf <b>Ja</b> stellen.</>,
		<>Die <b>Anwendungs-ID (Client-ID)</b> aus der Übersicht hier einfügen.</>,
	];
	return (
		<div className="setting-group">
			<h3>Microsoft-Login einrichten</h3>
			<div className="card">
				<div className="setting" style={{ alignItems: 'flex-start' }}>
					<div className="txt">
						<b>Azure-Client-ID</b>
						<span>{info?.msConfigured ? (s?.azureClientId ? 'Eigene ID aktiv.' : 'Im Launcher eingebaute ID aktiv.') : 'Noch nicht eingerichtet – ohne diese ID ist kein Microsoft-Login möglich.'}</span>
					</div>
					<input className="input mono" style={{ width: 330 }} placeholder="1a2b3c4d-1234-5678-9abc-def012345678" value={id} onChange={e => setId(e.target.value)} />
					<button className="btn primary" disabled={busy || (!valid && id.trim() !== '') || id.trim() === (s?.azureClientId ?? '')} onClick={() => save(id.trim())}>Speichern</button>
				</div>
				{!info?.msConfigured ? (
					<div className="setting" style={{ display: 'block' }}>
						<ol className="muted" style={{ margin: 0, paddingLeft: 20, lineHeight: 1.8, fontSize: 13 }}>{steps.map((st, i) => <li key={i}>{st}</li>)}</ol>
						<div className="notice" style={{ marginTop: 12 }}><AlertTriangle size={17} />
							<div>Neue Azure-Apps muss Mojang einmalig für Minecraft-Logins freischalten (Antrag über Mojangs Formular für den Minecraft-API-Zugriff). Bis dahin meldet der Launcher nach der Microsoft-Anmeldung „Mojang hat die Anmeldung abgelehnt“.</div>
						</div>
					</div>
				) : null}
			</div>
		</div>
	);
}

function Accounts() {
	const { accounts, login, refresh, info } = useApp();
	return (
		<>
			{!info?.msConfigured ? <AzureSetup /> : null}
			<div className="setting-group">
				<h3>Microsoft-Konten</h3>
				<div className="card">
					{accounts.map(a => (
						<div key={a.id} className="setting">
							<Head skin={a.skinUrl} size={38} />
							<div className="txt"><b>{a.name}</b><span className="mono">{a.id}</span></div>
							{a.active ? <span className="chip accent">Aktiv</span> : <button className="btn sm" onClick={async () => { await call('accounts:select', a.id); refresh(); }}>Verwenden</button>}
							<button className="btn sm danger" onClick={async () => { await call('accounts:remove', a.id); refresh(); }}><Trash2 size={14} />Abmelden</button>
						</div>
					))}
					<div className="setting">
						<div className="txt"><b>Konto hinzufügen</b><span>Die Anmeldung läuft direkt bei Microsoft. Dein Passwort sieht der Launcher nie.</span></div>
						<button className="btn primary" disabled={!info?.msConfigured} onClick={login}><LogIn size={16} />Mit Microsoft anmelden</button>
					</div>
				</div>
			</div>
			{info?.msConfigured ? <AzureSetup /> : null}
		</>
	);
}

function Discord() {
	const { settings: s, setSettings, info } = useApp();
	if (!s) return null;
	return (
		<div className="setting-group">
			<h3>Discord Rich Presence</h3>
			<div className="card">
				<div className="setting">
					<div className="txt">
						<b>Spielstatus in Discord anzeigen</b>
						<span>Zeigt in deinem Discord-Profil, welche Instanz und Minecraft-Version du spielst und seit wann. Dafür gibt der Launcher diese Angaben an die Discord-App weiter, die sie an Discord (USA) überträgt. Nur mit deiner Einwilligung (Art. 6 Abs. 1 lit. a DSGVO), jederzeit widerrufbar.</span>
					</div>
					<Toggle on={s.discordRpc} disabled={!info?.discordConfigured} onChange={v => setSettings({ discordRpc: v })} />
				</div>
			</div>
			{info && !info.discordConfigured ? <div className="notice" style={{ marginTop: 12 }}><AlertTriangle size={17} /><div>In diesem Build fehlt die Discord-Application-ID. Anleitung: <span className="mono">launcher/README.md</span></div></div> : null}
		</div>
	);
}

function Privacy() {
	const toast = useToast();
	const [data, setData] = useState<any>(null);
	const [confirm, setConfirm] = useState<null | 'accounts' | 'all'>(null);
	const [doc, setDoc] = useState(false);
	const { refresh } = useApp();
	return (
		<>
			<div className="notice info" style={{ marginBottom: 18 }}><ShieldCheck size={18} />
				<div>Der 3434 Launcher hat keine eigenen Server, kein Tracking und keine Werbung. Alle Daten liegen nur auf diesem Computer; Zugangs-Tokens werden verschlüsselt gespeichert.</div>
			</div>
			<div className="setting-group">
				<h3>Deine Rechte nach DSGVO</h3>
				<div className="card">
					<div className="setting">
						<div className="txt"><b>Meine Daten anzeigen</b><span>Auskunft über alle gespeicherten personenbezogenen Daten (Art. 15).</span></div>
						<button className="btn" onClick={async () => setData(await call('privacy:overview'))}><Eye size={15} />Anzeigen</button>
					</div>
					<div className="setting">
						<div className="txt"><b>Daten exportieren</b><span>Als ZIP-Datei in einem maschinenlesbaren Format (Art. 20).</span></div>
						<button className="btn" onClick={async () => { if (await call('privacy:export')) toast('ok', 'Export gespeichert'); }}><Download size={15} />Exportieren</button>
					</div>
					<div className="setting">
						<div className="txt"><b>Alle Konten abmelden</b><span>Löscht alle Konten und Tokens von diesem Computer.</span></div>
						<button className="btn danger" onClick={() => setConfirm('accounts')}><Trash2 size={15} />Abmelden</button>
					</div>
					<div className="setting">
						<div className="txt"><b>Alle Daten löschen</b><span>Löscht Konten, Einstellungen, Zustimmungen, Instanzen, Welten und Spieldateien (Art. 17). Der Launcher startet danach neu.</span></div>
						<button className="btn danger" onClick={() => setConfirm('all')}><Trash2 size={15} />Alles löschen</button>
					</div>
					<div className="setting">
						<div className="txt"><b>Datenschutzerklärung</b><span>Welche Daten wann an wen gehen.</span></div>
						<button className="btn" onClick={() => setDoc(true)}><FileText size={15} />Lesen</button>
					</div>
				</div>
			</div>
			{data ? (
				<Modal title="Meine Daten" icon={<ShieldCheck size={22} color="var(--accent)" />} onClose={() => setData(null)}>
					<p className="muted" style={{ marginTop: 0 }}>Gespeichert in <span className="mono">{data.dataFolder}</span></p>
					<pre className="console" style={{ height: 'auto', maxHeight: 420 }}>{JSON.stringify({ konten: data.accounts, zustimmung: data.consent, einstellungen: data.settings, instanzen: data.instances }, null, 2)}</pre>
				</Modal>
			) : null}
			{confirm ? (
				<Modal small title={confirm === 'all' ? 'Alle Daten löschen?' : 'Alle Konten abmelden?'} icon={<AlertTriangle size={22} color="var(--danger)" />} onClose={() => setConfirm(null)}
					footer={<><button className="btn ghost" onClick={() => setConfirm(null)}>Abbrechen</button>
						<button className="btn danger" onClick={async () => {
							await call('privacy:erase', confirm);
							setConfirm(null);
							await refresh();
							toast('ok', 'Alle Konten wurden abgemeldet');
						}}><Trash2 size={15} />{confirm === 'all' ? 'Endgültig löschen' : 'Abmelden'}</button></>}>
					<p className="muted" style={{ margin: 0 }}>{confirm === 'all'
						? 'Dabei werden auch alle Instanzen mit ihren Welten gelöscht. Das kann nicht rückgängig gemacht werden.'
						: 'Du kannst dich danach jederzeit wieder anmelden.'}</p>
				</Modal>
			) : null}
			{doc ? <LegalModal doc="privacy" onClose={() => setDoc(false)} /> : null}
		</>
	);
}

function Legal() {
	const [doc, setDoc] = useState<LegalDoc | null>(null);
	const { info } = useApp();
	const toast = useToast();
	return (
		<>
			<div className="setting-group">
				<h3>Rechtstexte · Version {info?.legalVersion}</h3>
				<div className="card">
					{(Object.keys(LEGAL_TITLES) as LegalDoc[]).map(d => (
						<div key={d} className="setting">
							<div className="txt"><b>{LEGAL_TITLES[d]}</b></div>
							<button className="btn" onClick={() => setDoc(d)}><FileText size={15} />Lesen</button>
						</div>
					))}
					<div className="setting">
						<div className="txt"><b>Zustimmung widerrufen</b><span>Beim nächsten Start fragt der Launcher erneut. Discord Rich Presence wird ausgeschaltet.</span></div>
						<button className="btn danger" onClick={async () => { await call('consent:revoke'); toast('ok', 'Zustimmung widerrufen'); }}>Widerrufen</button>
					</div>
				</div>
			</div>
			<p className="faint" style={{ fontSize: 12 }}>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.</p>
			{doc ? <LegalModal doc={doc} onClose={() => setDoc(null)} /> : null}
		</>
	);
}

function About() {
	const { info } = useApp();
	return (
		<div className="card" style={{ padding: 24, display: 'flex', gap: 20, alignItems: 'center' }}>
			<img src={logo} alt="" style={{ width: 72, height: 72, borderRadius: 18 }} />
			<div>
				<h2 style={{ margin: '0 0 4px' }}>3434 Launcher</h2>
				<div className="muted">Version {info?.version} · enthält 3434 Client für Minecraft {info?.mcVersion}</div>
				<div className="faint" style={{ fontSize: 12, marginTop: 8 }}>Bibliothek bereitgestellt über die Modrinth-API. Schrift: Geist (SIL OFL). Icons: Lucide (ISC).</div>
			</div>
		</div>
	);
}
