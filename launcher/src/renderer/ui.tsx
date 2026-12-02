import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { X, AlertCircle, CheckCircle2 } from 'lucide-react';
import type { Task } from './api';

// ---------------------------------------------------------------- toasts

type Toast = { id: number; kind: 'ok' | 'err'; text: string };
const ToastCtx = createContext<(kind: 'ok' | 'err', text: string) => void>(() => {});
export const useToast = () => useContext(ToastCtx);

export function ToastProvider({ children }: { children: React.ReactNode }) {
	const [list, setList] = useState<Toast[]>([]);
	const push = useCallback((kind: 'ok' | 'err', text: string) => {
		const id = Date.now() + Math.random();
		setList(l => [...l, { id, kind, text }]);
		setTimeout(() => setList(l => l.filter(t => t.id !== id)), kind === 'err' ? 7000 : 3500);
	}, []);
	return (
		<ToastCtx.Provider value={push}>
			{children}
			<div className="toast-wrap">
				{list.map(t => (
					<div key={t.id} className={`toast ${t.kind}`}>
						{t.kind === 'err' ? <AlertCircle size={17} /> : <CheckCircle2 size={17} />}
						<div>{t.text}</div>
					</div>
				))}
			</div>
		</ToastCtx.Provider>
	);
}

// ---------------------------------------------------------------- tasks (progress from the main process)

const TaskCtx = createContext<Record<string, Task>>({});
export const useTasks = () => useContext(TaskCtx);

export function TaskProvider({ children }: { children: React.ReactNode }) {
	const [tasks, setTasks] = useState<Record<string, Task>>({});
	useEffect(() => window.launcher.onTask(t => {
		setTasks(s => ({ ...s, [t.id]: t }));
		if (t.done >= t.total && t.total > 0 && t.label === 'Fertig')
			setTimeout(() => setTasks(s => { const n = { ...s }; delete n[t.id]; return n; }), 600);
	}), []);
	return <TaskCtx.Provider value={tasks}>{children}</TaskCtx.Provider>;
}

export function Progress({ value, indeterminate }: { value?: number; indeterminate?: boolean }) {
	return <div className={`progress ${indeterminate ? 'indet' : ''}`}><i style={{ width: `${Math.round((value ?? 0) * 100)}%` }} /></div>;
}

// ---------------------------------------------------------------- small widgets

export function Toggle({ on, onChange, disabled }: { on: boolean; onChange: (v: boolean) => void; disabled?: boolean }) {
	return <button type="button" className={`toggle ${on ? 'on' : ''}`} disabled={disabled} onClick={() => onChange(!on)} aria-pressed={on} />;
}

/** Player head from the skin texture (face + hat layer), no third-party avatar service. */
export function Head({ skin, size = 32 }: { skin?: string; size?: number }) {
	const scale = size / 8;
	const layer = (x: number): React.CSSProperties => ({
		backgroundImage: skin ? `url(${skin})` : undefined,
		backgroundSize: `${64 * scale}px ${64 * scale}px`,
		backgroundPosition: `-${x * scale}px -${8 * scale}px`,
	});
	return (
		<div className="head" style={{ width: size, height: size }}>
			{skin ? <><i style={layer(8)} /><i style={layer(40)} /></> : null}
		</div>
	);
}

export function Modal({ title, icon, onClose, children, footer, small }: {
	title: React.ReactNode; icon?: React.ReactNode; onClose: () => void; children: React.ReactNode; footer?: React.ReactNode; small?: boolean;
}) {
	useEffect(() => {
		const k = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
		window.addEventListener('keydown', k);
		return () => window.removeEventListener('keydown', k);
	}, [onClose]);
	return (
		<div className="backdrop" onMouseDown={e => e.target === e.currentTarget && onClose()}>
			<div className={`modal ${small ? 'sm' : ''}`}>
				<div className="modal-head">
					{icon}
					<div style={{ minWidth: 0 }}>{typeof title === 'string' ? <h2>{title}</h2> : title}</div>
					<button className="btn ghost icon close" onClick={onClose} aria-label="Schließen"><X size={18} /></button>
				</div>
				<div className="modal-body">{children}</div>
				{footer ? <div className="modal-foot">{footer}</div> : null}
			</div>
		</div>
	);
}

export function Img({ src, size, radius, fallback }: { src?: string | null; size: number; radius?: number; fallback: React.ReactNode }) {
	const [bad, setBad] = useState(false);
	return src && !bad
		? <img className="icon-box" src={src} onError={() => setBad(true)} style={{ width: size, height: size, borderRadius: radius }} alt="" />
		: <div className="icon-box" style={{ width: size, height: size, borderRadius: radius }}>{fallback}</div>;
}

// ---------------------------------------------------------------- markdown (safe subset, no raw HTML)

function inline(text: string, key: string): React.ReactNode[] {
	const out: React.ReactNode[] = [];
	const re = /(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)\s]+\)|https?:\/\/[^\s)|]+|\*[^*\s][^*]*\*)/g;
	let last = 0, m: RegExpExecArray | null, i = 0;
	while ((m = re.exec(text))) {
		if (m.index > last) out.push(text.slice(last, m.index));
		const t = m[0];
		const k = `${key}-${i++}`;
		if (t.startsWith('**')) out.push(<strong key={k}>{t.slice(2, -2)}</strong>);
		else if (t.startsWith('`')) out.push(<code key={k}>{t.slice(1, -1)}</code>);
		else if (t.startsWith('[')) {
			const mm = /\[([^\]]+)\]\(([^)\s]+)\)/.exec(t)!;
			out.push(<a key={k} href={mm[2]} target="_blank" rel="noreferrer">{mm[1]}</a>);
		} else if (t.startsWith('http')) out.push(<a key={k} href={t} target="_blank" rel="noreferrer">{t}</a>);
		else out.push(<em key={k}>{t.slice(1, -1)}</em>);
		last = m.index + t.length;
	}
	if (last < text.length) out.push(text.slice(last));
	return out;
}

export function Markdown({ text }: { text: string }) {
	const clean = text
		.replace(/<!--[\s\S]*?-->/g, '')
		.replace(/<img[^>]*src="([^"]+)"[^>]*>/gi, '![]($1)')
		.replace(/<br\s*\/?>/gi, '\n')
		.replace(/<\/?[a-z][^>]*>/gi, '');
	const lines = clean.split(/\r?\n/);
	const blocks: React.ReactNode[] = [];
	let i = 0, n = 0;
	while (i < lines.length) {
		const l = lines[i];
		const k = `b${n++}`;
		if (!l.trim()) { i++; continue; }
		const h = /^(#{1,6})\s+(.*)$/.exec(l);
		if (h) {
			const level = Math.min(3, h[1].length);
			blocks.push(React.createElement(`h${level}`, { key: k }, inline(h[2], k)));
			i++; continue;
		}
		const img = /^!\[[^\]]*\]\(([^)\s]+)\)/.exec(l.trim());
		if (img) { if (img[1].startsWith('https://cdn.modrinth.com')) blocks.push(<p key={k}><img src={img[1]} alt="" /></p>); i++; continue; }
		if (/^\|/.test(l.trim()) && i + 1 < lines.length && /^\|?\s*-{2,}/.test(lines[i + 1].trim())) {
			const row = (s: string) => s.trim().replace(/^\||\|$/g, '').split('|').map(c => c.trim());
			const head = row(l);
			i += 2;
			const body: string[][] = [];
			while (i < lines.length && /^\|/.test(lines[i].trim())) body.push(row(lines[i++]));
			blocks.push(
				<table key={k}><thead><tr>{head.map((c, j) => <th key={j}>{inline(c, `${k}h${j}`)}</th>)}</tr></thead>
					<tbody>{body.map((r, a) => <tr key={a}>{r.map((c, j) => <td key={j}>{inline(c, `${k}${a}${j}`)}</td>)}</tr>)}</tbody></table>);
			continue;
		}
		if (/^\s*([-*+]|\d+\.)\s+/.test(l)) {
			const ordered = /^\s*\d+\./.test(l);
			const items: string[] = [];
			while (i < lines.length && /^\s*([-*+]|\d+\.)\s+/.test(lines[i])) items.push(lines[i++].replace(/^\s*([-*+]|\d+\.)\s+/, ''));
			const li = items.map((t, j) => <li key={j}>{inline(t, `${k}${j}`)}</li>);
			blocks.push(ordered ? <ol key={k}>{li}</ol> : <ul key={k}>{li}</ul>);
			continue;
		}
		const para: string[] = [];
		while (i < lines.length && lines[i].trim() && !/^(#{1,6}\s|\s*([-*+]|\d+\.)\s|\||!\[)/.test(lines[i])) para.push(lines[i++]);
		if (!para.length) { i++; continue; }
		const parts: React.ReactNode[] = [];
		para.forEach((ln, j) => {
			const hard = / {2,}$|\\$/.test(ln);
			parts.push(...inline(ln.replace(/ {2,}$|\\$/, ''), `${k}l${j}`));
			if (j < para.length - 1) parts.push(hard ? <br key={`${k}br${j}`} /> : ' ');
		});
		blocks.push(<p key={k}>{parts}</p>);
	}
	return <div className="md">{blocks}</div>;
}
