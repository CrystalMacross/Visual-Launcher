import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Plus, Folder, Trash2, Puzzle, Image as ImageIcon, Sparkles, Terminal, Settings2, Package, Search, Clock, Timer } from 'lucide-react';
import { call, fmt, ContentEntry, ContentKind, Loader } from '../api';
import { useApp, InstIcon } from '../App';
import { Img, Modal, Toggle, useToast } from '../ui';
import { PlayButton } from './Home';

// ---------------------------------------------------------------- game log buffer (kept while pages change)

const logs: Record<string, string[]> = {};
const listeners = new Set<() => void>();
let version = 0;
window.launcher.onLog(({ id, line }) => {
	(logs[id] ??= []).push(line);
	if (logs[id].length > 4000) logs[id].splice(0, logs[id].length - 4000);
	version++;
	listeners.forEach(l => l());
});
const subscribe = (l: () => void) => { listeners.add(l); return () => { listeners.delete(l); }; };
function useLog(id: string) {
	useSyncExternalStore(subscribe, () => version);
	return logs[id] ?? [];
}

// ---------------------------------------------------------------- list

export function Instances() {
	const { instances, go } = useApp();
	const [create, setCreate] = useState(false);
	const [q, setQ] = useState('');
	const shown = instances.filter(i => i.name.toLowerCase().includes(q.toLowerCase()));
	return (
		<div className="page">
			<div className="page-head">
				<div><h1>Instanzen</h1><p>Jede Instanz hat eigene Mods, Ressourcenpakete, Shader und Welten.</p></div>
				<div className="actions"><button className="btn primary" onClick={() => setCreate(true)}><Plus size={16} />Neue Instanz</button></div>
			</div>
			<div className="toolbar"><div className="search"><Search size={17} /><input className="input" placeholder="Instanzen durchsuchen…" value={q} onChange={e => setQ(e.target.value)} /></div></div>
			<div className="inst-grid">
				{shown.map(i => (
					<div key={i.id} className={`card inst-card ${i.builtin ? 'builtin' : ''}`} onClick={() => go({ page: 'instance', id: i.id })}>
						<div className="top">
							<InstIcon inst={i} size={48} />
							<div style={{ minWidth: 0 }}>
								<h4>{i.name}</h4>
								<span className="faint" style={{ fontSize: 12 }}>{fmt.loader(i.loader)} {i.mc}</span>
							</div>
						</div>
						<div className="row faint" style={{ fontSize: 12, gap: 14 }}>
							<span className="row" style={{ gap: 5 }}><Clock size={13} />{fmt.ago(i.lastPlayed)}</span>
							<span className="row" style={{ gap: 5 }}><Timer size={13} />{fmt.time(i.playTimeMs)}</span>
						</div>
						<div className={`play ${i.running ? 'show' : ''}`} onClick={e => e.stopPropagation()}><PlayButton id={i.id} /></div>
					</div>
				))}
			</div>
			{create ? <CreateModal onClose={() => setCreate(false)} /> : null}
		</div>
	);
}

function CreateModal({ onClose }: { onClose: () => void }) {
	const { refresh, go, settings, info } = useApp();
	const toast = useToast();
	const [name, setName] = useState('');
	const [versions, setVersions] = useState<{ id: string; type: string }[]>([]);
	const [mc, setMc] = useState(info?.mcVersion ?? '1.21.11');
	const [loader, setLoader] = useState<Loader>('fabric');
	const [loaderVersions, setLV] = useState<string[]>([]);
	const [lv, setLv] = useState('');
	const [busy, setBusy] = useState(false);
	useEffect(() => { call('versions:list').then(setVersions).catch(e => toast('err', e.message)); }, []);
	useEffect(() => {
		setLV([]); setLv('');
		if (loader !== 'vanilla') call<string[]>('versions:loaders', loader, mc).then(l => setLV(l.slice(0, 30))).catch(() => {});
	}, [loader, mc]);
	const submit = async () => {
		setBusy(true);
		try {
			const i = await call('instances:create', name || `${fmt.loader(loader)} ${mc}`, mc, loader, lv || undefined);
			await refresh();
			onClose();
			go({ page: 'instance', id: i.id });
		} catch (e: any) { toast('err', e.message); setBusy(false); }
	};
	return (
		<Modal small title="Neue Instanz" onClose={onClose}
			footer={<><button className="btn ghost" onClick={onClose}>Abbrechen</button><button className="btn primary" disabled={busy || (loader !== 'vanilla' && !loaderVersions.length)} onClick={submit}>{busy ? <div className="spinner" /> : <Plus size={16} />}Erstellen</button></>}>
			<div className="col" style={{ gap: 16 }}>
				<div className="field"><label>Name</label><input className="input" placeholder={`${fmt.loader(loader)} ${mc}`} value={name} onChange={e => setName(e.target.value)} autoFocus /></div>
				<div className="field"><label>Mod-Loader</label>
					<div className="seg">{(['vanilla', 'fabric', 'quilt'] as Loader[]).map(l => <button key={l} className={loader === l ? 'on' : ''} onClick={() => setLoader(l)}>{fmt.loader(l)}</button>)}</div>
				</div>
				<div className="row" style={{ alignItems: 'flex-start' }}>
					<div className="field" style={{ flex: 1 }}><label>Minecraft-Version</label>
						<select className="select" value={mc} onChange={e => setMc(e.target.value)}>
							{versions.filter(v => v.type === 'release' || settings?.showSnapshots).map(v => <option key={v.id} value={v.id}>{v.id}</option>)}
						</select>
					</div>
					{loader !== 'vanilla' ? (
						<div className="field" style={{ flex: 1 }}><label>{fmt.loader(loader)}-Version</label>
							<select className="select" value={lv} onChange={e => setLv(e.target.value)} disabled={!loaderVersions.length}>
								<option value="">{loaderVersions.length ? 'Neueste stabile' : `Nicht für ${mc} verfügbar`}</option>
								{loaderVersions.map(v => <option key={v} value={v}>{v}</option>)}
							</select>
						</div>
					) : null}
				</div>
			</div>
		</Modal>
	);
}

// ---------------------------------------------------------------- detail

const KINDS: { id: ContentKind; label: string; icon: React.ReactNode; type: string }[] = [
	{ id: 'mods', label: 'Mods', icon: <Puzzle size={15} />, type: 'mod' },
	{ id: 'resourcepacks', label: 'Ressourcenpakete', icon: <ImageIcon size={15} />, type: 'resourcepack' },
	{ id: 'shaderpacks', label: 'Shader', icon: <Sparkles size={15} />, type: 'shader' },
];

export function InstanceView({ id }: { id: string }) {
	const { instances, go, refresh } = useApp();
	const toast = useToast();
	const inst = instances.find(i => i.id === id);
	const [tab, setTab] = useState<ContentKind | 'log' | 'settings'>(inst?.loader === 'vanilla' ? 'resourcepacks' : 'mods');
	const [items, setItems] = useState<ContentEntry[] | null>(null);
	const [name, setName] = useState(inst?.name ?? '');
	const [confirmDelete, setConfirmDelete] = useState(false);
	const log = useLog(id);
	const consoleRef = useRef<HTMLDivElement>(null);

	const loadContent = async () => {
		if (tab === 'log' || tab === 'settings') return;
		setItems(await call('instances:content', id, tab));
	};
	useEffect(() => { setItems(null); loadContent(); }, [tab, id, inst?.running]);
	useEffect(() => { if (tab === 'log' && consoleRef.current) consoleRef.current.scrollTop = consoleRef.current.scrollHeight; }, [log.length, tab]);

	if (!inst) return <div className="page"><div className="empty">Instanz nicht gefunden.</div></div>;
	const kind = KINDS.find(k => k.id === tab);

	return (
		<div className="page">
			<div className="inst-head">
				<InstIcon inst={inst} size={76} />
				<div style={{ flex: 1, minWidth: 0 }}>
					<h1>{inst.name}</h1>
					<div className="row" style={{ flexWrap: 'wrap' }}>
						<span className="chip accent">{fmt.loader(inst.loader)}{inst.loaderVersion ? ' ' + inst.loaderVersion : ''}</span>
						<span className="chip">Minecraft {inst.mc}</span>
						<span className="chip"><Timer size={12} />{fmt.time(inst.playTimeMs)}</span>
						<span className="chip"><Clock size={12} />{fmt.ago(inst.lastPlayed)}</span>
					</div>
				</div>
				<button className="btn icon" title="Ordner öffnen" onClick={() => call('instances:openFolder', id)}><Folder size={17} /></button>
				<PlayButton id={id} big />
			</div>

			<div className="toolbar">
				<div className="tabs">
					{KINDS.filter(k => k.id !== 'mods' || inst.loader !== 'vanilla').map(k => <button key={k.id} className={`tab ${tab === k.id ? 'active' : ''}`} onClick={() => setTab(k.id)}>{k.icon}{k.label}</button>)}
					<button className={`tab ${tab === 'log' ? 'active' : ''}`} onClick={() => setTab('log')}><Terminal size={15} />Konsole</button>
					<button className={`tab ${tab === 'settings' ? 'active' : ''}`} onClick={() => setTab('settings')}><Settings2 size={15} />Einstellungen</button>
				</div>
				<div style={{ flex: 1 }} />
				{kind ? <button className="btn primary" onClick={() => go({ page: 'library', target: id, type: kind.type })}><Plus size={16} />{kind.label} hinzufügen</button> : null}
			</div>

			{kind ? (
				<div className="card content-list">
					{items === null ? <div className="empty"><div className="spinner" style={{ margin: 'auto' }} /></div> : !items.length ? (
						<div className="empty"><Package size={34} /><div>Noch keine {kind.label} installiert.</div></div>
					) : items.map(c => (
						<div key={c.file} className={`content-row ${c.enabled ? '' : 'off'}`}>
							<Img src={c.icon} size={40} radius={10} fallback={kind.icon} />
							<div style={{ minWidth: 0 }}>
								<div style={{ fontWeight: 600, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{c.title ?? c.file.replace(/\.disabled$/, '')}</div>
								<div className="faint" style={{ fontSize: 12 }}>{c.version ? `${c.version} · ` : ''}{c.file.replace(/\.disabled$/, '')} · {fmt.size(c.size)}</div>
							</div>
							<Toggle on={c.enabled} disabled={inst.builtin && c.file.startsWith('3434-client')} onChange={async on => { await call('instances:toggle', id, tab, c.file, on); loadContent(); }} />
							<button className="btn ghost sm icon" title="Entfernen" disabled={inst.builtin && c.file.startsWith('3434-client')}
								onClick={async () => { await call('instances:removeContent', id, tab, c.file); loadContent(); }}><Trash2 size={15} /></button>
						</div>
					))}
				</div>
			) : tab === 'log' ? (
				<div className="console" ref={consoleRef}>
					{log.length ? log.map((l, i) => <div key={i} className={/ERROR|Exception|FATAL/.test(l) ? 'err' : /WARN/.test(l) ? 'warn' : ''}>{l}</div>) : <span className="faint">Noch keine Ausgabe. Starte die Instanz, um das Spiel-Log hier zu sehen.</span>}
				</div>
			) : (
				<div className="card">
					<div className="setting">
						<div className="txt"><b>Name</b><span>So heißt die Instanz im Launcher.</span></div>
						<input className="input" style={{ width: 260 }} value={name} disabled={inst.builtin} onChange={e => setName(e.target.value)}
							onBlur={async () => { if (name.trim() && name !== inst.name) { await call('instances:update', id, { name: name.trim() }); refresh(); } }} />
					</div>
					<div className="setting">
						<div className="txt"><b>Spielordner</b><span>Welten, Screenshots, Konfigurationen und Mods dieser Instanz.</span></div>
						<button className="btn" onClick={() => call('instances:openFolder', id)}><Folder size={15} />Öffnen</button>
					</div>
					{!inst.builtin ? (
						<div className="setting">
							<div className="txt"><b>Instanz löschen</b><span>Entfernt die Instanz mit allen Welten und Mods von diesem Computer.</span></div>
							{confirmDelete ? (
								<div className="row">
									<button className="btn ghost" onClick={() => setConfirmDelete(false)}>Abbrechen</button>
									<button className="btn danger" onClick={async () => {
										try { await call('instances:remove', id); await refresh(); go({ page: 'instances' }); toast('ok', `${inst.name} gelöscht`); }
										catch (e: any) { toast('err', e.message); }
									}}><Trash2 size={15} />Endgültig löschen</button>
								</div>
							) : <button className="btn danger" disabled={inst.running} onClick={() => setConfirmDelete(true)}><Trash2 size={15} />Löschen</button>}
						</div>
					) : null}
				</div>
			)}
		</div>
	);
}
