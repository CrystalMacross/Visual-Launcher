// Boot, navigation, top bar and the events coming from the launcher core.

import { call, on, appWindow } from './api.js';
import { Background } from './bg.js';
import { t, setLanguage } from './i18n.js';
import { store } from './store.js';
import { h, ic, clear, toast, toastError, menu, modal, letter } from './ui.js';
import { openLogin, progressText, progressFraction } from './components.js';
import { showImportResults } from './views/instance.js';
import * as home from './views/home.js';
import * as instances from './views/instances.js';
import * as instance from './views/instance.js';
import * as library from './views/library.js';
import * as settings from './views/settings.js';
import * as privacy from './views/privacy.js';

const VIEWS = { home, instances, instance, library, settings, privacy };
const NAV = [
  { id: 'home', icon: 'home', label: 'nav.home' },
  { id: 'instances', icon: 'layers', label: 'nav.instances' },
  { id: 'library', icon: 'library', label: 'nav.library' },
  { id: 'settings', icon: 'settings', label: 'nav.settings' },
  { id: 'privacy', icon: 'shield', label: 'nav.privacy' },
];

const app = {
  bg: null,
  cleanup: null,
  current: null,
  rerender() {
    drawNav();
    drawAccount();
    route(true);
  },
};

function parseHash() {
  const parts = (location.hash || '#/home').replace(/^#\/?/, '').split('/').filter(Boolean);
  const name = VIEWS[parts[0]] ? parts[0] : 'home';
  return { name, params: parts.slice(1).map(decodeURIComponent) };
}

function route(force = false) {
  const { name, params } = parseHash();
  const key = `${name}/${params.join('/')}`;
  if (!force && key === app.current) return;
  app.current = key;
  app.cleanup?.();
  app.cleanup = null;
  const view = document.getElementById('view');
  clear(view);
  const container = h('div.view-enter');
  view.append(container);
  view.scrollTop = 0;
  app.cleanup = VIEWS[name].render(container, params, app) || null;
  drawNav();
  drawProgress();
}

function drawNav() {
  const nav = clear(document.getElementById('nav'));
  const { name } = parseHash();
  const active = name === 'instance' ? 'instances' : name;
  for (const item of NAV) {
    const running = item.id === 'instances' && store.running.size > 0;
    nav.append(h(`button.nav-item${active === item.id ? '.active' : ''}`, { title: t(item.label), onclick: () => { location.hash = `#/${item.id}`; } },
      ic(item.icon), h('span', t(item.label)), running ? h('span.nav-badge') : null));
  }
  const chip = document.getElementById('running-chip');
  const runningNames = [...store.running].map((id) => store.instance(id)?.name).filter(Boolean);
  chip.hidden = !runningNames.length;
  clear(chip);
  chip.title = runningNames.length ? t('running.one', { name: runningNames.join(', ') }) : '';
  if (runningNames.length) chip.append(h('span.dot'), h('span.long', t('running.one', { name: runningNames.join(', ') })), h('span.short', t('running.short')));
}

async function drawAccount() {
  const card = clear(document.getElementById('account-card'));
  const account = store.account();
  const avatar = h('div.avatar', account ? letter(account.name) : ic('user'));
  card.append(avatar,
    h('div.account-meta',
      h('span.account-name', account ? account.name : t('account.signin')),
      h('span.account-sub', account ? (account.signedIn ? t('account.microsoft') : t('account.expired')) : t('account.none'))),
    ic('chevronUp'));
  card.lastElementChild.classList.add('chev');
  card.title = account ? `${account.name} – ${account.signedIn ? t('account.microsoft') : t('account.expired')}` : t('account.signin');
  if (account) card.append(h(`span.account-state${account.signedIn ? '' : '.expired'}`));
  if (account) {
    const url = await store.avatar(account.uuid);
    if (url) clear(avatar).append(h('img', { src: url, alt: '' }));
  }
}

function accountMenu(anchor) {
  if (!store.accounts.length) {
    openLogin();
    return;
  }
  const items = [{ label: t('account.title') }];
  for (const account of store.accounts) {
    items.push({
      icon: account.selected ? 'check' : 'user',
      text: account.name + (account.signedIn ? '' : ` · ${t('account.expired')}`),
      onClick: async () => {
        if (!account.signedIn) { openLogin(); return; }
        try { await call('select_account', { uuid: account.uuid }); await store.refreshAccounts(); } catch (e) { toastError(e); }
      },
    });
  }
  items.push('-', { icon: 'plus', text: t('account.add'), onClick: () => openLogin() });
  const current = store.account();
  if (current) {
    items.push({
      icon: 'logout', text: `${t('account.logout')} (${current.name})`, danger: true,
      onClick: async () => {
        try { await call('logout', { uuid: current.uuid }); store.avatars.delete(current.uuid); await store.refreshAccounts(); } catch (e) { toastError(e); }
      },
    });
  }
  const close = menu(anchor, items);
  const el = document.querySelector('.menu');
  if (el) {
    const rect = anchor.getBoundingClientRect();
    el.style.left = `${rect.left}px`;
    el.style.width = `${rect.width}px`;
    el.style.top = `${rect.top - el.offsetHeight - 8}px`;
  }
  return close;
}

// ---- progress dock (downloads that run outside the view showing them) ----
const pills = new Map();

function progressVisibleElsewhere(task) {
  const { name, params } = parseHash();
  if (name === 'instance' && params[0] === task) return true;
  if (name === 'home' && store.selectedInstance()?.id === task) return true;
  return false;
}

function drawProgress() {
  const dock = document.getElementById('progress-dock');
  for (const [task, p] of store.progress) {
    if (p.stage === 'running' || progressVisibleElsewhere(task)) {
      pills.get(task)?.el.remove();
      pills.delete(task);
      continue;
    }
    let pill = pills.get(task);
    if (!pill) {
      const inst = store.instance(task);
      const title = h('div.p-title', inst ? inst.name : task.startsWith('install:') ? t('lib.installing') : task);
      const text = h('div.dim');
      const fill = h('i');
      const bar = h('div.bar', fill);
      const el = h('div.pill', h('div.spinner'), h('div.p-text', title, text, bar),
        inst ? h('button.btn.ghost.sm.icon', { title: t('common.cancel'), onclick: () => { call('cancel_task', { task: `prepare:${task}` }); call('cancel_task', { task: `launch:${task}` }); } }, ic('close')) : null);
      dock.append(el);
      pill = { el, text, fill, bar };
      pills.set(task, pill);
    }
    const fraction = progressFraction(p);
    pill.text.textContent = progressText(p);
    pill.bar.classList.toggle('indet', !fraction);
    pill.fill.style.width = `${Math.round(fraction * 100)}%`;
  }
  for (const [task, pill] of pills) {
    if (!store.progress.has(task)) {
      pill.el.remove();
      pills.delete(task);
    }
  }
}

// ---- drag & drop of files onto the window ----
function dropTarget() {
  const { name, params } = parseHash();
  if (name === 'instance' && store.instance(params[0])) return store.instance(params[0]);
  if (name === 'home') return store.selectedInstance();
  return null;
}

function physicalToCss(position) {
  const ratio = window.devicePixelRatio || 1;
  return { x: (position?.x || 0) / ratio, y: (position?.y || 0) / ratio };
}

function overIcon(position) {
  const el = document.getElementById('instance-icon-target');
  if (!el || !position) return false;
  const { x, y } = physicalToCss(position);
  const r = el.getBoundingClientRect();
  return x >= r.left - 10 && x <= r.right + 10 && y >= r.top - 10 && y <= r.bottom + 10;
}

const IMAGE = /\.(png|jpe?g|webp|gif|bmp)$/i;

function setupDrop() {
  const zone = document.getElementById('dropzone');
  const show = (payload) => {
    const inst = dropTarget();
    const paths = payload?.paths || [];
    const iconDrop = paths.length === 1 && IMAGE.test(paths[0]) && overIcon(payload.position);
    document.getElementById('instance-icon-target')?.classList.toggle('drop', iconDrop);
    if (iconDrop) { zone.hidden = true; return; }
    zone.hidden = false;
    clear(zone.querySelector('.dropzone-icon')).append(ic(inst ? 'upload' : 'alert'));
    zone.querySelector('.dropzone-title').textContent = inst ? t('drop.title') : t('common.error');
    zone.querySelector('.dropzone-sub').textContent = inst ? t('drop.sub', { name: inst.name }) : t('drop.noInstance');
  };
  const hide = () => { zone.hidden = true; document.getElementById('instance-icon-target')?.classList.remove('drop'); };
  on('tauri://drag-enter', show);
  on('tauri://drag-over', (p) => { if (!zone.hidden || document.getElementById('instance-icon-target')) show({ ...p, paths: lastPaths }); });
  on('tauri://drag-leave', hide);
  let lastPaths = [];
  on('tauri://drag-enter', (p) => { lastPaths = p?.paths || []; });
  on('tauri://drag-drop', async (payload) => {
    hide();
    const inst = dropTarget();
    const paths = payload?.paths || [];
    if (!inst || !paths.length) return;
    try {
      if (paths.length === 1 && IMAGE.test(paths[0]) && overIcon(payload.position)) {
        await call('set_instance_icon_bytes', { id: inst.id, path: paths[0] });
        await store.refreshInstances();
        return;
      }
      showImportResults(await call('import_content', { id: inst.id, paths }), inst);
    } catch (e) { toastError(e); }
  });
}

// ---- events from the core ----
function setupEvents() {
  on('progress', (p) => {
    if (p.stage === 'running') store.progress.delete(p.task);
    else store.progress.set(p.task, p);
    store.emit('progress', p.task);
    drawProgress();
  });
  on('prepared', async (r) => {
    store.progress.delete(r.id);
    drawProgress();
    await store.refreshInstances();
    if (!r.ok && r.error?.code !== 'cancelled') toastError(r.error, t('prep.failed'));
  });
  on('game-state', async (s) => {
    if (s.running) store.running.add(s.id);
    else store.running.delete(s.id);
    store.progress.delete(s.id);
    if (s.exit) store.exits.set(s.id, s.exit);
    app.bg.setPaused(store.running.size > 0);
    drawNav();
    drawProgress();
    store.emit('running', s.id);
    if (!s.running) {
      await store.refreshInstances();
      const exit = s.exit;
      const name = store.instance(s.id)?.name || s.id;
      if (exit && !exit.killed && exit.code && exit.code !== 0) {
        toast(t('game.crashed'), t('game.crashedText', { code: exit.code }), 'bad', 12000);
        location.hash = `#/instance/${s.id}/console`;
      } else {
        toast(t('game.ended'), name, 'info', 3000);
      }
    }
  });
  on('game-log', (batch) => {
    const log = store.log(batch.id);
    log.push(...batch.lines);
    if (log.length > 4000) log.splice(0, log.length - 4000);
    store.emit('log', batch.id);
  });
  store.on((what) => {
    if (what === 'accounts') { drawAccount(); }
    if (what === 'instances') drawNav();
  });
}

function privacyNotice() {
  if (store.settings.privacyNoticeSeen) return;
  modal((close) => {
    const done = async (goTo) => {
      await store.saveSettings({ privacyNoticeSeen: true }).catch(() => {});
      close();
      if (goTo) location.hash = goTo;
    };
    return h('div',
      h('div.privacy-mini', { style: { marginBottom: '10px' } }, h('div.shield', ic('shield')), h('h2', { style: { margin: '8px 0 0' } }, t('notice.title'))),
      h('p.muted', t('notice.text')),
      h('div.promise', h('span.chip.good', ic('check'), t('privacy.promise1')), h('span.chip.good', ic('check'), t('privacy.promise2')), h('span.chip.good', ic('check'), t('privacy.promise4'))),
      h('div.modal-actions', h('button.btn.ghost', { onclick: () => done('#/privacy') }, t('notice.more')), h('button.btn.primary', { onclick: () => done() }, t('notice.ok'))));
  }, { dismissable: false });
}

async function boot() {
  document.getElementById('tb-min').addEventListener('click', () => appWindow.minimize());
  document.getElementById('tb-max').addEventListener('click', () => appWindow.toggleMaximize());
  document.getElementById('tb-close').addEventListener('click', () => appWindow.close());
  document.getElementById('account-card').addEventListener('click', (e) => accountMenu(e.currentTarget));
  // the window is ours: no browser context menu, no accidental reloads
  document.addEventListener('contextmenu', (e) => { if (!e.target.closest('input, textarea, .console, .md')) e.preventDefault(); });
  document.addEventListener('keydown', (e) => { if ((e.key === 'F5') || (e.ctrlKey && e.key.toLowerCase() === 'r')) e.preventDefault(); });

  try {
    await store.loadAll();
  } catch (e) {
    document.getElementById('view').append(h('div.empty', h('h3', t('common.error')), h('div', e.message || String(e))));
    return;
  }
  setLanguage(store.settings.language);
  app.bg = new Background();
  app.bg.setLevel(store.settings.effects);
  app.bg.setPaused(store.running.size > 0);
  setupEvents();
  setupDrop();
  window.addEventListener('hashchange', () => route());
  drawAccount();
  route(true);
  privacyNotice();
}

boot();
