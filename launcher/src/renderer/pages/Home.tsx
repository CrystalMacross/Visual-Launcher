import React, { useEffect, useState } from 'react';
import { Play, Clock, Timer, Package, Square, ArrowRight, Download, Heart } from 'lucide-react';
import { call, fmt } from '../api';
import { useApp, InstIcon } from '../App';
import { Progress, useTasks, Img } from '../ui';
import logo from '../logo.png';
import { ProjectModal } from './Library';

export function PlayButton({ id, big }: { id: string; big?: boolean }) {
	const { instances, launch } = useApp();
	const tasks = useTasks();
	const inst = instances.find(i => i.id === id);
	const t = tasks[`launch:${id}`];
	const [busy, setBusy] = useState(false);
	const working = busy && !inst?.running;
	if (inst?.running) {
		return <button className={`btn danger ${big ? 'play-btn' : ''}`} onClick={() => call('instances:stop', id)}><Square size={16} />Beenden</button>;
	}
	return (
		<>
			<button className={`btn primary ${big ? 'play-btn' : ''}`} disabled={working}
				onClick={async () => { setBusy(true); try { await launch(id); } finally { setBusy(false); } }}>
				{working ? <div className="spinner" /> : <Play size={big ? 19 : 16} fill="currentColor" />}
				{working ? 'Startet…' : 'Spielen'}
			</button>
			{big && working && t ? (
				<div className="play-status">
					<div className="label"><span>{t.label}</span><span>{t.total > 1 ? `${t.done} / ${t.total}` : ''}</span></div>
					<Progress value={t.total ? t.done / t.total : 0} indeterminate={t.total <= 1} />
				</div>
			) : null}
		</>
	);
}

export function Home() {
	const { instances, go, info, accounts } = useApp();
	const client = instances.find(i => i.builtin);
	const recent = instances.filter(i => !i.builtin).slice(0, 4);
	const totalPlay = instances.reduce((a, i) => a + (i.playTimeMs ?? 0), 0);
	const [popular, setPopular] = useState<any[] | null>(null);
	const [open, setOpen] = useState<string | null>(null);
	const active = accounts.find(a => a.active);

	useEffect(() => {
		call('mr:search', { query: '', type: 'mod', gameVersion: info?.mcVersion ?? '1.21.11', loader: 'fabric', sort: 'downloads', limit: 8 })
			.then(r => setPopular(r.hits)).catch(() => setPopular([]));
	}, [info?.mcVersion]);

	return (
		<div className="page">
			<div className="hero">
				<img className="logo-big" src={logo} alt="" />
				<div className="eyebrow">
					<span className="chip accent">Minecraft {client?.mc ?? '1.21.11'}</span>
					<span className="chip">Fabric</span>
					<span className="chip">53 Module</span>
				</div>
				<h2>{active ? <>Willkommen zurück,<br /><em>{active.name}</em></> : <>Spiel schärfer mit<br /><em>3434 Client</em></>}</h2>
				<p>PvP-Client mit Prediction, Styles, VFX, Shield Tweaks und mehr FPS. Alles eingebaut – einfach auf Spielen klicken.</p>
				<div className="play-row">{client ? <PlayButton id={client.id} big /> : null}</div>
			</div>

			<div className="grid-stats">
				<div className="card stat"><div className="ic"><Timer size={19} /></div><div><b>{fmt.time(client?.playTimeMs)}</b><span>Spielzeit 3434 Client</span></div></div>
				<div className="card stat"><div className="ic"><Clock size={19} /></div><div><b>{fmt.ago(client?.lastPlayed)}</b><span>Zuletzt gespielt</span></div></div>
				<div className="card stat"><div className="ic"><Package size={19} /></div><div><b>{instances.length} Instanzen</b><span>{fmt.time(totalPlay)} insgesamt</span></div></div>
			</div>

			{recent.length ? (
				<>
					<div className="section-head"><h3>Deine Instanzen</h3><button className="btn ghost sm more" onClick={() => go({ page: 'instances' })}>Alle anzeigen<ArrowRight size={14} /></button></div>
					<div className="inst-grid" style={{ marginBottom: 30 }}>
						{recent.map(i => (
							<div key={i.id} className="card inst-card" onClick={() => go({ page: 'instance', id: i.id })}>
								<div className="top"><InstIcon inst={i} size={42} /><div style={{ minWidth: 0 }}><h4>{i.name}</h4><span className="faint" style={{ fontSize: 12 }}>{fmt.loader(i.loader)} {i.mc}</span></div></div>
								<span className="faint" style={{ fontSize: 12 }}>{fmt.ago(i.lastPlayed)}</span>
							</div>
						))}
					</div>
				</>
			) : null}

			<div className="section-head"><h3>Beliebt auf Modrinth</h3><button className="btn ghost sm more" onClick={() => go({ page: 'library' })}>Bibliothek öffnen<ArrowRight size={14} /></button></div>
			{popular === null ? <div className="muted">Lädt…</div> : popular.length === 0 ? <div className="muted">Modrinth ist gerade nicht erreichbar.</div> : (
				<div className="featured">
					{popular.map(p => (
						<div key={p.project_id} className="card project" onClick={() => setOpen(p.project_id)}>
							<Img src={p.icon_url} size={48} radius={12} fallback={<Package size={20} />} />
							<div style={{ minWidth: 0 }}>
								<h4>{p.title}</h4>
								<div className="desc">{p.description}</div>
								<div className="meta"><span><Download size={13} />{fmt.num(p.downloads)}</span><span><Heart size={13} />{fmt.num(p.follows)}</span></div>
							</div>
						</div>
					))}
				</div>
			)}
			{open ? <ProjectModal id={open} onClose={() => setOpen(null)} /> : null}
		</div>
	);
}
