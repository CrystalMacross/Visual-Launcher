import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { Home as HomeIcon, Compass, Boxes, Settings as SettingsIcon, Minus, Square, X, Copy, LogIn, Check, Trash2, UserPlus } from 'lucide-react';
import { call, Account, AppInfo, Instance, Settings, fmt } from './api';
import { Head, useToast } from './ui';
import logo from './logo.png';
import { Home } from './pages/Home';
import { Library } from './pages/Library';
import { Instances, InstanceView } from './pages/Instances';
import { SettingsPage } from './pages/Settings';
import { Onboarding } from './pages/Onboarding';

export type Route =
	| { page: 'home' } | { page: 'library'; target?: string; type?: string }
	| { page: 'instances' } | { page: 'instance'; id: string } | { page: 'settings'; section?: string };

interface AppState {
	info: AppInfo | null;
	accounts: Account[];
	instances: Instance[];
	settings: Settings | null;
	route: Route;
	go: (r: Route) => void;
	refresh: () => Promise<void>;
	login: () => Promise<void>;
	launch: (id: string) => Promise<void>;
	setSettings: (p: Partial<Settings>) => Promise<void>;
	reloadInfo: () => Promise<void>;
}
const Ctx = createContext<AppState>(null as any);
export const useApp = () => useContext(Ctx);

export function App() {
	const toast = useToast();
	const [info, setInfo] = useState<AppInfo | null>(null);
	const [consented, setConsented] = useState<boolean | null>(null);
	const [accounts, setAccounts] = useState<Account[]>([]);
	const [instances, setInstances] = useState<Instance[]>([]);
	const [settings, setS] = useState<Settings | null>(null);
	const [route, go] = useState<Route>({ page: 'home' });
	const [maximized, setMax] = useState(false);

	const refresh = useCallback(async () => {
		const [a, i, s] = await Promise.all([call('accounts:list'), call('instances:list'), call('settings:get')]);
		setAccounts(a); setInstances(i); setS(s);
	}, []);

	useEffect(() => {
		call('app:info').then(setInfo);
		call('consent:get').then(c => setConsented(!!c));
		refresh();
		const offs = [
			window.launcher.onInstance(() => refresh()),
			window.launcher.onWindow(e => setMax(e.maximized)),
		];
		return () => offs.forEach(o => o());
	}, [refresh]);

	const reloadInfo = useCallback(async () => { setInfo(await call('app:info')); }, []);

	const login = useCallback(async () => {
		const i = await call<AppInfo>('app:info');
		setInfo(i);
		if (!i.msConfigured) {
			toast('err', 'Microsoft-Login ist noch nicht eingerichtet. Trage zuerst die Azure-Client-ID ein.');
			go({ page: 'settings', section: 'accounts' });
			return;
		}
		try {
			const a = await call<Account>('accounts:login');
			toast('ok', `Angemeldet als ${a.name}`);
			await refresh();
		} catch (e: any) {
			if (!/abgebrochen/.test(e.message)) toast('err', e.message);
		}
	}, [refresh, toast]);

	const launch = useCallback(async (id: string) => {
		try {
			if (!accounts.length) { toast('err', 'Bitte melde dich zuerst mit Microsoft an.'); return; }
			await call('instances:launch', id);
			await refresh();
		} catch (e: any) {
			toast('err', e.message);
		}
	}, [accounts.length, refresh, toast]);

	const setSettings = useCallback(async (p: Partial<Settings>) => { setS(await call('settings:set', p)); }, []);

	const state: AppState = { info, accounts, instances, settings, route, go, refresh, login, launch, setSettings, reloadInfo };

	return (
		<Ctx.Provider value={state}>
			<div className="app">
				<div className="titlebar">
					<div className="brand"><img src={logo} alt="" />3434 Launcher</div>
					<div className="spacer" />
					<div className="winctl">
						<button onClick={() => call('win:minimize')} aria-label="Minimieren"><Minus size={15} /></button>
						<button onClick={() => call('win:maximize')} aria-label="Maximieren">{maximized ? <Copy size={13} /> : <Square size={12} />}</button>
						<button className="close" onClick={() => call('win:close')} aria-label="Schließen"><X size={16} /></button>
					</div>
				</div>
				{consented === false ? <Onboarding onDone={() => { setConsented(true); refresh(); }} /> : null}
				<div className="body">
					<Sidebar />
					<main className="main">
						{route.page === 'home' && <Home />}
						{route.page === 'library' && <Library key={(route.target ?? '') + (route.type ?? '')} initialTarget={route.target} initialType={route.type as any} />}
						{route.page === 'instances' && <Instances />}
						{route.page === 'instance' && <InstanceView key={route.id} id={route.id} />}
						{route.page === 'settings' && <SettingsPage key={route.section ?? ''} section={route.section} />}
					</main>
				</div>
			</div>
		</Ctx.Provider>
	);
}

function Sidebar() {
	const { route, go, instances } = useApp();
	const item = (r: Route, icon: React.ReactNode, label: string, count?: number) => (
		<button className={`nav-item ${route.page === r.page ? 'active' : ''}`} onClick={() => go(r)}>
			{icon}{label}{count != null ? <span className="count">{count}</span> : null}
		</button>
	);
	return (
		<aside className="sidebar">
			{item({ page: 'home' }, <HomeIcon size={18} />, 'Start')}
			{item({ page: 'library' }, <Compass size={18} />, 'Bibliothek')}
			{item({ page: 'instances' }, <Boxes size={18} />, 'Instanzen', instances.length)}
			<div className="nav-label">Zuletzt gespielt</div>
			{instances.slice(0, 5).map(i => (
				<div key={i.id} className={`nav-inst ${route.page === 'instance' && route.id === i.id ? 'active' : ''}`} onClick={() => go({ page: 'instance', id: i.id })}>
					<InstIcon inst={i} size={22} />
					<span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{i.name}</span>
					{i.running ? <span className="dot" title="Läuft" /> : null}
				</div>
			))}
			<div className="grow" />
			{item({ page: 'settings' }, <SettingsIcon size={18} />, 'Einstellungen')}
			<AccountSwitcher />
		</aside>
	);
}

export function InstIcon({ inst, size }: { inst: Instance; size: number }) {
	if (inst.builtin) return <img src={logo} alt="" style={{ width: size, height: size, borderRadius: size / 4 }} />;
	if (inst.icon) return <img src={inst.icon} alt="" style={{ width: size, height: size, borderRadius: size / 4, objectFit: 'cover' }} />;
	return (
		<div style={{ width: size, height: size, borderRadius: size / 4, background: 'linear-gradient(135deg,#1c2420,#101412)', display: 'grid', placeItems: 'center', fontSize: size * 0.42, fontWeight: 700, color: 'var(--accent)', border: '1px solid var(--line)' }}>
			{inst.name.slice(0, 1).toUpperCase()}
		</div>
	);
}

function AccountSwitcher() {
	const { accounts, login, refresh, info } = useApp();
	const [open, setOpen] = useState(false);
	const active = accounts.find(a => a.active) ?? accounts[0];
	useEffect(() => {
		if (!open) return;
		const close = () => setOpen(false);
		setTimeout(() => window.addEventListener('click', close), 0);
		return () => window.removeEventListener('click', close);
	}, [open]);
	if (!active) {
		return (
			<button className="btn primary" style={{ marginTop: 8, height: 42 }} onClick={login} title={info && !info.msConfigured ? 'Microsoft-Login ist noch nicht eingerichtet' : undefined}>
				<LogIn size={17} />Mit Microsoft anmelden
			</button>
		);
	}
	return (
		<div className="account" style={{ marginTop: 8 }} onClick={e => { e.stopPropagation(); setOpen(o => !o); }}>
			<Head skin={active.skinUrl} size={34} />
			<div className="who"><b>{active.name}</b><span>Microsoft-Konto</span></div>
			{open ? (
				<div className="menu" onClick={e => e.stopPropagation()}>
					{accounts.map(a => (
						<div key={a.id} className="item" onClick={async () => { await call('accounts:select', a.id); await refresh(); setOpen(false); }}>
							<Head skin={a.skinUrl} size={24} />
							<span style={{ flex: 1 }}>{a.name}</span>
							{a.active ? <Check size={15} color="var(--accent)" /> : (
								<button className="btn ghost sm icon" title="Konto entfernen" onClick={async e => { e.stopPropagation(); await call('accounts:remove', a.id); await refresh(); }}><Trash2 size={14} /></button>
							)}
						</div>
					))}
					<hr />
					<div className="item" onClick={() => { setOpen(false); login(); }}><UserPlus size={16} />Konto hinzufügen</div>
				</div>
			) : null}
		</div>
	);
}

export { fmt };
