// Small DOM toolkit: safe element building (text is never parsed as HTML), modals, menus, toasts, formatting.

import { icon } from './icons.js';
import { t, errorText, getLanguage } from './i18n.js';

/** h('div.card#id', { onclick, class, ... }, ...children) */
export function h(spec, attrs = {}, ...children) {
  const m = /^([a-z0-9-]+)?((?:[.#][\w-]+)*)$/i.exec(spec);
  const el = document.createElement(m && m[1] ? m[1] : 'div');
  for (const part of (m ? m[2] : '').match(/[.#][\w-]+/g) || []) {
    if (part[0] === '.') el.classList.add(part.slice(1));
    else el.id = part.slice(1);
  }
  if (attrs instanceof Node || typeof attrs === 'string' || Array.isArray(attrs)) {
    children.unshift(attrs);
    attrs = {};
  }
  for (const [key, value] of Object.entries(attrs || {})) {
    if (value === undefined || value === null || value === false) continue;
    if (key.startsWith('on') && typeof value === 'function') el.addEventListener(key.slice(2).toLowerCase(), value);
    else if (key === 'class') el.className += (el.className ? ' ' : '') + value;
    else if (key === 'style' && typeof value === 'object') Object.assign(el.style, value);
    else if (key === 'dataset') Object.assign(el.dataset, value);
    else if (key in el && typeof value !== 'string') el[key] = value;
    else el.setAttribute(key, value === true ? '' : String(value));
  }
  append(el, children);
  return el;
}

export function append(el, children) {
  for (const child of children.flat(Infinity)) {
    if (child === null || child === undefined || child === false) continue;
    el.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
  return el;
}

export const ic = (name) => icon(name);
export const clear = (el) => { while (el.firstChild) el.firstChild.remove(); return el; };

// ---- formatting ----
export function bytes(n) {
  if (!n) return '0 MB';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) { n /= 1000; i++; }
  return `${n.toLocaleString(getLanguage(), { maximumFractionDigits: n < 10 && i > 1 ? 1 : 0 })} ${units[i]}`;
}
export function mib(mb) {
  return mb >= 1024 ? `${(mb / 1024).toLocaleString(getLanguage(), { maximumFractionDigits: 1 })} GB` : `${mb} MB`;
}
export function count(n) {
  return new Intl.NumberFormat(getLanguage(), { notation: 'compact', maximumFractionDigits: 1 }).format(n || 0);
}
export function duration(secs) {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  if (h > 0) return getLanguage() === 'de' ? `${h} Std. ${m} Min.` : `${h} h ${m} min`;
  return getLanguage() === 'de' ? `${m} Min.` : `${m} min`;
}
export function ago(secs) {
  if (!secs) return '';
  const diff = Date.now() / 1000 - secs;
  if (diff < 90) return t('time.now');
  if (diff < 3600) return t('time.min', { n: Math.round(diff / 60) });
  if (diff < 86400) return t('time.h', { n: Math.round(diff / 3600) });
  if (diff < 172800) return t('time.yesterday');
  return t('time.d', { n: Math.round(diff / 86400) });
}
export function ms(n) {
  return n < 1000 ? `${Math.max(1, Math.round(n))} ms` : `${(n / 1000).toLocaleString(getLanguage(), { maximumFractionDigits: 1 })} s`;
}

// ---- toasts ----
const TOAST_ICONS = { good: 'check', bad: 'alert', warn: 'alert', info: 'info' };
export function toast(title, text = '', kind = 'info', timeout = 4800) {
  const el = h(`div.toast.${kind}`, h('div.t-icon', ic(TOAST_ICONS[kind] || 'info')), h('div', h('div.t-title', title), text ? h('div.t-text', text) : null));
  document.getElementById('toasts').append(el);
  const close = () => { el.classList.add('out'); setTimeout(() => el.remove(), 300); };
  el.addEventListener('click', close);
  setTimeout(close, timeout);
}
export function toastError(error, title = t('common.error')) {
  if (error && error.code === 'cancelled') return;
  toast(title, errorText(error), 'bad', 7000);
}

// ---- modal ----
export function modal(build, { wide = false, dismissable = true } = {}) {
  const root = document.getElementById('modal-root');
  const box = h(`div.modal${wide ? '.wide' : ''}`);
  const back = h('div.modal-back', box);
  let closed = false;
  const close = () => {
    if (closed) return;
    closed = true;
    back.style.opacity = '0';
    back.style.transition = 'opacity .2s';
    setTimeout(() => back.remove(), 200);
    document.removeEventListener('keydown', onKey);
  };
  const onKey = (e) => { if (e.key === 'Escape' && dismissable) close(); };
  document.addEventListener('keydown', onKey);
  back.addEventListener('mousedown', (e) => { if (e.target === back && dismissable) close(); });
  if (dismissable) box.append(h('button.btn.ghost.sm.icon.modal-close', { onclick: close, 'aria-label': t('common.close') }, ic('close')));
  append(box, [build(close)]);
  root.append(back);
  const first = box.querySelector('input, select, textarea, .btn.primary');
  if (first) setTimeout(() => first.focus(), 60);
  return close;
}

export function confirmDialog({ title, text, confirm, danger = false }) {
  return new Promise((resolve) => {
    let answered = false;
    const close = modal((close) => h('div',
      h('h2', title),
      h('p.muted', text),
      h('div.modal-actions',
        h('button.btn.ghost', { onclick: () => { answered = true; resolve(false); close(); } }, t('common.cancel')),
        h(`button.btn${danger ? '.danger' : '.primary'}`, { onclick: () => { answered = true; resolve(true); close(); } }, confirm))));
    const check = setInterval(() => {
      if (!document.body.contains(document.querySelector('.modal')) && !answered) { clearInterval(check); resolve(false); }
      if (answered) clearInterval(check);
    }, 300);
    return close;
  });
}

// ---- context menu ----
export function menu(anchor, items, { align = 'left' } = {}) {
  const root = document.getElementById('menu-root');
  clear(root);
  const el = h('div.menu');
  for (const item of items) {
    if (item === '-') { el.append(h('hr')); continue; }
    if (item.label && !item.onClick) { el.append(h('div.menu-label', item.label)); continue; }
    el.append(h(`button${item.danger ? '.danger' : ''}`, { onclick: () => { close(); item.onClick(); } }, item.icon ? (item.icon instanceof Node ? item.icon : ic(item.icon)) : null, h('span', item.text)));
  }
  root.append(el);
  const rect = anchor.getBoundingClientRect();
  const width = el.offsetWidth;
  let left = align === 'right' ? rect.right - width : rect.left;
  let top = rect.bottom + 6;
  if (top + el.offsetHeight > window.innerHeight - 10) top = rect.top - el.offsetHeight - 6;
  left = Math.max(10, Math.min(left, window.innerWidth - width - 10));
  el.style.left = `${left}px`;
  el.style.top = `${top}px`;
  const close = () => { el.remove(); document.removeEventListener('mousedown', outside, true); document.removeEventListener('keydown', esc); };
  const outside = (e) => { if (!el.contains(e.target)) close(); };
  const esc = (e) => { if (e.key === 'Escape') close(); };
  setTimeout(() => { document.addEventListener('mousedown', outside, true); document.addEventListener('keydown', esc); });
  return close;
}

// ---- form controls ----
export function toggle(checked, onChange, { disabled = false } = {}) {
  const input = h('input', { type: 'checkbox', checked, disabled, onchange: () => onChange(input.checked, input) });
  return h('label.switch', input, h('span'));
}

export function segmented(options, value, onChange) {
  const el = h('div.segmented');
  const indicator = h('div.seg-indicator');
  el.append(indicator);
  const buttons = options.map((o) => {
    const b = h('button', { type: 'button', onclick: () => { select(o.value); onChange(o.value); } }, o.icon ? ic(o.icon) : null, o.label);
    b.dataset.value = o.value;
    el.append(b);
    return b;
  });
  function select(v) {
    for (const b of buttons) b.classList.toggle('active', b.dataset.value === String(v));
    requestAnimationFrame(() => {
      const active = buttons.find((b) => b.classList.contains('active'));
      if (active) { indicator.style.left = `${active.offsetLeft}px`; indicator.style.width = `${active.offsetWidth}px`; }
    });
  }
  select(value);
  el.select = select;
  new ResizeObserver(() => select(buttons.find((b) => b.classList.contains('active'))?.dataset.value)).observe(el);
  return el;
}

export function select(options, value, onChange, cls = '') {
  const el = h(`select.input${cls}`, { onchange: () => onChange(el.value) });
  for (const o of options) el.append(h('option', { value: o.value, selected: String(o.value) === String(value) }, o.label));
  return el;
}

/** A letter avatar for things without a picture. */
export function letter(name) {
  return (name || '?').trim().charAt(0).toUpperCase() || '?';
}

/** Debounce for search inputs. */
export function debounce(fn, wait = 300) {
  let timer;
  return (...args) => { clearTimeout(timer); timer = setTimeout(() => fn(...args), wait); };
}
