import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Search, Download, Heart, Package, Puzzle, Image as ImageIcon, Sparkles, Layers, Plus, Check, ExternalLink, RefreshCw } from 'lucide-react';
import { call, fmt, ProjectType, Instance } from '../api';
import { useApp } from '../App';
import { Img, Markdown, Modal, Progress, useTasks, useToast } from '../ui';

const TYPES: { id: ProjectType; label: string; icon: React.ReactNode }[] = [
	{ id: 'mod', label: 'Mods', icon: <Puzzle size={15} /> },
	{ id: 'resourcepack', label: 'Ressourcenpakete', icon: <ImageIcon size={15} /> },
	{ id: 'shader', label: 'Shader', icon: <Sparkles size={15} /> },
	{ id: 'modpack', label: 'Modpacks', icon: <Layers size={15} /> },
];
const SORTS = [['relevance', 'Relevanz'], ['downloads', 'Downloads'], ['follows', 'Beliebtheit'], ['newest', 'Neueste'], ['updated', 'Aktualisiert']];

export function Library({ initialTarget, initialType }: { initialTarget?: string; initialType?: ProjectType }) {
	const { instances, info } = useApp();
	const [type, setType] = useState<ProjectType>(initialType ?? 'mod');
	const [query, setQuery] = useState('');
	const [sort, setSort] = useState('relevance');
	const [target, setTarget] = useState(initialTarget ?? '3434-client');
	const [version, setVersion] = useState<string>('');
	const [cats, setCats] = useState<string[]>([]);
	const [allCats, setAllCats] = useState<any[]>([]);
	const [hits, setHits] = useState<any[]>([]);
	const [total, setTotal] = useState(0);
	const [loading, setLoading] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [open, setOpen] = useState<string | null>(null);
	const inst = instances.find(i => i.id === target);
	const gameVersion = version || inst?.mc || info?.mcVersion || '';
	const seq = useRef(0);

	useEffect(() => { call<any[]>('mr:categories').then(setAllCats).catch(() => {}); }, []);
	useEffect(() => { setCats([]); }, [type]);

	const typeCats = useMemo(() => allCats.filter(c => c.project_type === type && c.header !== 'resolutions' && c.header !== 'performance impact').slice(0, 18), [allCats, type]);

	const load = async (offset: number) => {
		const id = ++seq.current;
		setLoading(true); setError(null);
		try {
			const r = await call('mr:search', {
				query, type, sort, offset, limit: 24, categories: cats,
				gameVersion: type === 'modpack' && !version ? undefined : gameVersion,
				loader: type === 'mod' && inst && inst.loader !== 'vanilla' ? inst.loader : type === 'modpack' ? undefined : undefined,
			});
			if (id !== seq.current) return;
			setHits(h => offset ? [...h, ...r.hits] : r.hits);
			setTotal(r.total_hits);
		} catch (e: any) {
			if (id === seq.current) setError(e.message);
		} finally {
			if (id === seq.current) setLoading(false);
		}
	};

	useEffect(() => {
		const t = setTimeout(() => load(0), query ? 280 : 0);
		return () => clearTimeout(t);
		// eslint-disable-next-line react-hooks/exhaustive-deps
	}, [query, type, sort, target, version, cats.join(',')]);

	return (
		<div className="page">
			<div className="page-head">
				<div><h1>Bibliothek</h1><p>Alles von Modrinth – Mods, Ressourcenpakete, Shader und Modpacks.</p></div>
				{type !== 'modpack' ? (
					<div className="actions" style={{ alignItems: 'center' }}>
						<span className="faint" style={{ fontSize: 13 }}>Installieren in</span>
						<select className="select" style={{ width: 220 }} value={target} onChange={e => { setTarget(e.target.value); setVersion(''); }}>
							{instances.map(i => <option key={i.id} value={i.id}>{i.name} · {fmt.loader(i.loader)} {i.mc}</option>)}
						</select>
					</div>
				) : null}
			</div>

			<div className="toolbar">
				<div className="tabs">{TYPES.map(t => <button key={t.id} className={`tab ${type === t.id ? 'active' : ''}`} onClick={() => setType(t.id)}>{t.icon}{t.label}</button>)}</div>
			</div>
			<div className="toolbar">
				<div className="search"><Search size={17} /><input className="input" placeholder={`${TYPES.find(t => t.id === type)!.label} durchsuchen…`} value={query} onChange={e => setQuery(e.target.value)} autoFocus /></div>
				<select className="select" style={{ width: 160 }} value={sort} onChange={e => setSort(e.target.value)}>{SORTS.map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select>
				<VersionSelect value={version} placeholder={type === 'modpack' ? 'Alle Versionen' : `Version: ${inst?.mc ?? ''}`} onChange={setVersion} />
			</div>
			{typeCats.length ? (
				<div className="filters">
					{typeCats.map(c => (
						<span key={c.name} className={`chip click ${cats.includes(c.name) ? 'on' : ''}`} onClick={() => setCats(s => s.includes(c.name) ? s.filter(x => x !== c.name) : [...s, c.name])}>
							{c.name.replace(/-/g, ' ')}
						</span>
					))}
				</div>
			) : null}

			{error ? (
				<div className="empty"><Package size={34} /><div>Modrinth ist gerade nicht erreichbar.</div><div className="faint" style={{ fontSize: 12, margin: '6px 0 14px' }}>{error}</div><button className="btn" onClick={() => load(0)}><RefreshCw size={15} />Erneut versuchen</button></div>
			) : (
				<>
					<div className="project-grid">
						{hits.map(p => <ProjectCard key={p.project_id} p={p} inst={type === 'modpack' ? undefined : inst} onOpen={() => setOpen(p.project_id)} />)}
					</div>
					{!loading && !hits.length ? <div className="empty"><Search size={34} /><div>Keine Ergebnisse.</div></div> : null}
					<div style={{ display: 'flex', justifyContent: 'center', marginTop: 20 }}>
						{loading ? <div className="spinner" /> : hits.length < total ? <button className="btn" onClick={() => load(hits.length)}>Mehr laden</button> : null}
					</div>
				</>
			)}
			{open ? <ProjectModal id={open} target={type === 'modpack' ? undefined : target} onClose={() => setOpen(null)} /> : null}
		</div>
	);
}

function VersionSelect({ value, onChange, placeholder }: { value: string; onChange: (v: string) => void; placeholder: string }) {
	const { settings } = useApp();
	const [list, setList] = useState<{ id: string; type: string }[]>([]);
	useEffect(() => { call('versions:list').then(setList).catch(() => {}); }, []);
	return (
		<select className="select" style={{ width: 170 }} value={value} onChange={e => onChange(e.target.value)}>
			<option value="">{placeholder}</option>
			{list.filter(v => v.type === 'release' || settings?.showSnapshots).map(v => <option key={v.id} value={v.id}>{v.id}</option>)}
		</select>
	);
}

function useInstall(projectId: string, target?: string) {
	const toast = useToast();
	const { refresh, go } = useApp();
	const tasks = useTasks();
	const [state, setState] = useState<'idle' | 'busy' | 'done'>('idle');
	const t = tasks[`install:${projectId}`];
	const run = async (versionId?: string) => {
		if (!target) return;
		setState('busy');
		try {
			const names = await call<string[]>('mr:install', target, projectId, versionId);
			toast('ok', names.length > 1 ? `Installiert: ${names.join(', ')}` : `${names[0]} installiert`);
			setState('done');
			refresh();
		} catch (e: any) { toast('err', e.message); setState('idle'); }
	};
	const modpack = async (versionId: string) => {
		setState('busy');
		try {
			const inst = await call<Instance>('mr:installModpack', versionId);
			toast('ok', `${inst.name} wurde als Instanz installiert`);
			setState('done');
			await refresh();
			go({ page: 'instance', id: inst.id });
		} catch (e: any) { toast('err', e.message); setState('idle'); }
	};
	return { state, run, modpack, task: t };
}

function ProjectCard({ p, inst, onOpen }: { p: any; inst?: Instance; onOpen: () => void }) {
	const { state, run } = useInstall(p.project_id, inst?.id);
	return (
		<div className="card project" onClick={onOpen}>
			<Img src={p.icon_url} size={64} radius={14} fallback={<Package size={24} />} />
			<div style={{ minWidth: 0 }}>
				<h4>{p.title}<span className="by">von {p.author}</span></h4>
				<div className="desc">{p.description}</div>
				<div className="meta">
					<span><Download size={13} />{fmt.num(p.downloads)}</span>
					<span><Heart size={13} />{fmt.num(p.follows)}</span>
					{(p.display_categories ?? p.categories ?? []).slice(0, 2).map((c: string) => <span key={c} className="chip" style={{ height: 20, fontSize: 11 }}>{c}</span>)}
				</div>
			</div>
			{inst ? (
				<div className="quick" onClick={e => e.stopPropagation()}>
					<button className={`btn sm ${state === 'done' ? '' : 'primary'}`} disabled={state !== 'idle'} onClick={() => run()}>
						{state === 'busy' ? <div className="spinner" /> : state === 'done' ? <Check size={14} /> : <Plus size={14} />}
						{state === 'done' ? 'Installiert' : 'Installieren'}
					</button>
				</div>
			) : null}
		</div>
	);
}

export function ProjectModal({ id, target, onClose }: { id: string; target?: string; onClose: () => void }) {
	const { instances } = useApp();
	const [p, setP] = useState<any>(null);
	const [versions, setVersions] = useState<any[] | null>(null);
	const [tab, setTab] = useState<'about' | 'versions'>('about');
	const [tgt, setTgt] = useState(target ?? '3434-client');
	const inst = instances.find(i => i.id === tgt);
	const isPack = p?.project_type === 'modpack';
	const { state, run, modpack, task } = useInstall(id, isPack ? undefined : tgt);
	const toast = useToast();

	useEffect(() => { call('mr:project', id).then(setP).catch(e => toast('err', e.message)); }, [id]);
	useEffect(() => {
		if (!p || !inst) return;
		setVersions(null);
		const loaders = p.project_type === 'resourcepack' ? ['minecraft'] : p.project_type === 'mod' && inst.loader !== 'vanilla' ? [inst.loader] : undefined;
		call('mr:versions', id, isPack ? undefined : loaders, isPack ? undefined : [inst.mc]).then(setVersions).catch(() => setVersions([]));
	}, [p, tgt]);

	return (
		<Modal onClose={onClose}
			icon={<Img src={p?.icon_url} size={56} radius={14} fallback={<Package size={22} />} />}
			title={<><h2>{p?.title ?? 'Lädt…'}</h2><div className="muted" style={{ fontSize: 13, marginTop: 2 }}>{p?.description}</div></>}
			footer={p ? (
				<>
					<button className="btn ghost" onClick={() => call('app:openExternal', `https://modrinth.com/${p.project_type}/${p.slug}`)}><ExternalLink size={15} />Auf Modrinth</button>
					<div style={{ flex: 1 }}>{state === 'busy' && task ? <Progress value={task.total ? task.done / task.total : 0} indeterminate={task.total <= 1} /> : null}</div>
					{isPack ? (
						<button className="btn primary" disabled={state !== 'idle' || !versions?.length} onClick={() => modpack(versions![0].id)}>
							{state === 'busy' ? <div className="spinner" /> : <Download size={16} />}Als Instanz installieren
						</button>
					) : (
						<>
							<select className="select" style={{ width: 200 }} value={tgt} onChange={e => setTgt(e.target.value)}>
								{instances.map(i => <option key={i.id} value={i.id}>{i.name}</option>)}
							</select>
							<button className="btn primary" disabled={state !== 'idle' || !versions?.length} onClick={() => run()}>
								{state === 'busy' ? <div className="spinner" /> : state === 'done' ? <Check size={16} /> : <Download size={16} />}
								{state === 'done' ? 'Installiert' : versions && !versions.length ? 'Nicht kompatibel' : 'Installieren'}
							</button>
						</>
					)}
				</>
			) : null}>
			{!p ? <div className="spinner" /> : (
				<>
					<div className="row" style={{ marginBottom: 16, flexWrap: 'wrap' }}>
						<span className="chip"><Download size={12} />{fmt.num(p.downloads)}</span>
						<span className="chip"><Heart size={12} />{fmt.num(p.followers)}</span>
						{p.license?.id ? <span className="chip">{p.license.id}</span> : null}
						{(p.loaders ?? []).filter((l: string) => l !== 'minecraft').slice(0, 4).map((l: string) => <span key={l} className="chip accent">{l}</span>)}
						<div style={{ flex: 1 }} />
						<div className="tabs">
							<button className={`tab ${tab === 'about' ? 'active' : ''}`} onClick={() => setTab('about')}>Beschreibung</button>
							<button className={`tab ${tab === 'versions' ? 'active' : ''}`} onClick={() => setTab('versions')}>Versionen</button>
						</div>
					</div>
					{tab === 'about' ? (
						<>
							{p.gallery?.length ? <div className="gallery">{p.gallery.slice(0, 8).map((g: any) => <img key={g.url} src={g.url} alt={g.title ?? ''} />)}</div> : null}
							<Markdown text={p.body ?? ''} />
						</>
					) : (
						<div className="versions">
							{versions === null ? <div className="spinner" /> : !versions.length ? <div className="muted">Keine Version passt zu {inst ? `${fmt.loader(inst.loader)} ${inst.mc}` : 'dieser Auswahl'}.</div> : versions.slice(0, 40).map(v => (
								<div key={v.id} className="version-row">
									<div style={{ minWidth: 0 }}>
										<b>{v.name || v.version_number}</b> <span className={`badge-type ${v.version_type}`}>{v.version_type}</span>
										<div className="faint" style={{ fontSize: 12 }}>{v.loaders.join(', ')} · {v.game_versions.slice(-3).join(', ')} · {new Date(v.date_published).toLocaleDateString('de-DE')}</div>
									</div>
									<span className="faint" style={{ fontSize: 12 }}>{fmt.num(v.downloads)} Downloads</span>
									{isPack
										? <button className="btn sm" disabled={state !== 'idle'} onClick={() => modpack(v.id)}><Download size={14} />Installieren</button>
										: <button className="btn sm" disabled={state === 'busy'} onClick={() => run(v.id)}><Download size={14} />Installieren</button>}
								</div>
							))}
						</div>
					)}
				</>
			)}
		</Modal>
	);
}
