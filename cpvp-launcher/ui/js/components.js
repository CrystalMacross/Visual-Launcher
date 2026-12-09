// Pieces used by several views: instance pictures, the play button, dialogs for new instances and signing in.

import { call } from './api.js';
import { presetIcon, PRESET_NAMES } from './icons.js';
import { t, errorText } from './i18n.js';
import { store } from './store.js';
import { h, ic, clear, toast, toastError, modal, segmented, select, ms, bytes } from './ui.js';

/** Minecraft versions the built-in mods exist for (newest first). */
export const builtinVersions = () => store.info?.bundledGameVersions?.length ? store.info.bundledGameVersions : [store.info?.bundledGameVersion].filter(Boolean);

export function instanceIcon(inst, size) {
  const el = h(`div.inst-icon.preset-${inst?.icon || 'crystal'}`);
  if (size) Object.assign(el.style, { width: `${size}px`, height: `${size}px` });
  if (inst?.icon === 'custom' && inst.iconData) el.append(h('img', { src: inst.iconData, alt: '' }));
  else el.append(presetIcon(inst?.icon || 'crystal'));
  return el;
}

export function versionLabel(inst) {
  const loader = inst.loader === 'fabric' ? 'Fabric' : 'Vanilla';
  return `${inst.gameVersion} · ${loader}`;
}

const STAGES = { metadata: 'stage.metadata', java: 'stage.java', libraries: 'stage.libraries', assets: 'stage.assets', mods: 'stage.mods', starting: 'stage.starting', running: 'stage.running' };

/** "Spieldateien · 45 % · 120 MB von 480 MB" */
export function progressText(p) {
  if (!p) return '';
  const stage = t(STAGES[p.stage] || 'stage.metadata');
  if (p.bytesTotal > 0) {
    const pct = Math.min(100, Math.floor((p.bytes / p.bytesTotal) * 100));
    return `${stage} · ${pct} % · ${bytes(p.bytes)} / ${bytes(p.bytesTotal)}`;
  }
  if (p.total > 0) return `${stage} · ${p.done}/${p.total}`;
  return stage;
}

export function progressFraction(p) {
  if (!p) return 0;
  if (p.bytesTotal > 0) return Math.min(1, p.bytes / p.bytesTotal);
  if (p.total > 0) return Math.min(1, p.done / p.total);
  return 0;
}

/** Starts an instance (signing in first if needed). */
export async function playInstance(inst) {
  if (!inst) return;
  if (store.running.has(inst.id)) {
    await call('kill_game', { id: inst.id }).catch(toastError);
    return;
  }
  // A second click while the game is starting would start it twice.
  if (store.launching.has(inst.id)) return;
  const account = store.account();
  if (!account || !account.signedIn) {
    const ok = await openLogin();
    if (!ok) return;
  }
  store.launching.add(inst.id);
  store.emit('launch');
  try {
    const result = await call('launch', { id: inst.id });
    store.startup.set(inst.id, result.startupMs);
    toast(t('game.started', { name: inst.name }), t('play.startedIn', { ms: ms(result.startupMs) }), 'good', 3500);
  } catch (e) {
    if (e.code === 'auth.relogin' || e.code === 'auth.no_account') {
      toast(errorText(e), '', 'warn');
      if (await openLogin()) return playInstance(inst);
    } else {
      toastError(e);
    }
  } finally {
    store.launching.delete(inst.id);
    store.progress.delete(inst.id);
    store.emit('launch');
  }
}

/** The big play button with its status line; updates itself. */
export function playButton(inst, { compact = false } = {}) {
  const wrap = h(`div.hero-side${compact ? '.compact' : ''}`);
  const button = h('button.play', { type: 'button', onclick: () => playInstance(store.instance(inst.id) || inst) });
  const status = h('div.play-status');
  wrap.append(button);
  if (!compact) wrap.append(status);
  const fill = h('div.play-fill');

  function update() {
    const current = store.instance(inst.id) || inst;
    const running = store.running.has(inst.id);
    const progress = store.progress.get(inst.id);
    const busy = !running && (store.launching.has(inst.id) || !!progress);
    clear(button);
    button.classList.toggle('busy', busy);
    button.classList.toggle('running', running);
    button.append(fill);
    if (running) {
      button.append(ic('stop'), h('span', t('play.stop')));
      status.textContent = t('play.running');
    } else if (busy) {
      fill.style.width = `${Math.round(progressFraction(progress) * 100)}%`;
      button.append(h('div.spinner'), h('span', progress ? t(STAGES[progress.stage] || 'play.preparing') : t('play.preparing')));
      status.textContent = progress ? progressText(progress) : t('play.preparing');
    } else {
      fill.style.width = '0';
      const account = store.account();
      button.append(ic('play'), h('span', account?.signedIn ? t('play.play') : t('play.signin')));
      const last = store.startup.get(inst.id);
      status.textContent = last ? t('play.startedIn', { ms: ms(last) }) : current.prepared ? t('play.ready') : t('play.firstStart');
    }
    button.style.textTransform = 'uppercase';
  }
  update();
  const off = store.on((what) => {
    if (!wrap.isConnected) return off();
    if (['progress', 'launch', 'running', 'instances', 'accounts'].includes(what)) update();
  });
  return wrap;
}

// ---- new instance ----
export function openCreateInstance(onCreated) {
  modal((close) => {
    const name = h('input.input', { placeholder: t('new.namePh'), maxlength: 48, value: 'Crystal PvP' });
    let loader = 'fabric';
    let iconName = 'crystal';
    let versions = [];
    const versionSelect = h('select.input', { disabled: true }, h('option', t('new.loading')));
    const snapshots = h('input', { type: 'checkbox' });
    const note = h('div.notice.info');
    const createBtn = h('button.btn.primary', { disabled: true }, ic('plus'), t('new.create'));

    const updateNote = () => {
      const version = versionSelect.value;
      const entry = versions.find((v) => v.id === version);
      clear(note);
      if (loader === 'fabric' && entry && !entry.fabric) {
        note.className = 'notice';
        note.append(ic('alert'), h('span', t('new.noFabric')));
        createBtn.disabled = true;
        return;
      }
      createBtn.disabled = !version;
      note.className = 'notice info';
      const builtin = loader === 'fabric' && builtinVersions().includes(version) && store.info.bundledVersion;
      note.append(ic(builtin ? 'sparkles' : 'info'), h('span', builtin ? t('new.essentialsOn') : t('new.essentialsOff', { version: builtinVersions().join(' / ') })));
    };
    const loadVersions = async () => {
      try {
        versions = await call('game_versions', { snapshots: snapshots.checked });
        clear(versionSelect);
        for (const v of versions) {
          versionSelect.append(h('option', { value: v.id, selected: v.id === store.info.bundledGameVersion }, v.kind === 'snapshot' ? `${v.id} (Snapshot)` : v.id));
        }
        versionSelect.disabled = false;
      } catch (e) {
        clear(versionSelect).append(h('option', errorText(e)));
      }
      updateNote();
    };
    versionSelect.addEventListener('change', updateNote);
    snapshots.addEventListener('change', loadVersions);
    loadVersions();

    const icons = h('div.icon-grid');
    const drawIcons = () => {
      clear(icons);
      for (const preset of PRESET_NAMES) {
        icons.append(h(`button${preset === iconName ? '.on' : ''}`, { type: 'button', title: preset, onclick: () => { iconName = preset; drawIcons(); } }, instanceIcon({ icon: preset })));
      }
    };
    drawIcons();

    createBtn.addEventListener('click', async () => {
      createBtn.disabled = true;
      try {
        const inst = await call('create_instance', { new: { name: name.value.trim() || 'Crystal PvP', gameVersion: versionSelect.value, loader, icon: iconName } });
        await store.refreshInstances();
        store.settings.selectedInstance = inst.id;
        close();
        onCreated?.(inst);
      } catch (e) {
        createBtn.disabled = false;
        toastError(e);
      }
    });

    return h('div.stack',
      h('h2', t('new.title')),
      h('div.field', h('label.field-label', t('new.name')), name),
      h('div.row', { style: { alignItems: 'flex-end', gap: '14px' } },
        h('div.field', { style: { flex: 1 } }, h('label.field-label', t('new.version')), versionSelect),
        h('div.field', h('label.field-label', t('new.loader')), segmented([{ value: 'fabric', label: t('new.fabric') }, { value: 'vanilla', label: t('new.vanilla') }], loader, (v) => { loader = v; updateNote(); }))),
      h('label.row.small.dim', snapshots, t('new.snapshots')),
      h('div.field', h('label.field-label', t('new.icon')), icons),
      note,
      h('div.modal-actions', h('button.btn.ghost', { onclick: close }, t('common.cancel')), createBtn));
  }, { wide: true });
}

// ---- sign in ----
const STEPS = ['browser', 'microsoft', 'xbox', 'minecraft', 'profile'];

/** Resolves to true when an account is signed in. */
export function openLogin() {
  return new Promise((resolve) => {
    let done = false;
    let unlisten = null;
    const close = modal((close) => {
      const body = h('div');
      const stepsEl = h('div.steps');
      const actions = h('div.modal-actions');

      function showStart(error) {
        clear(body);
        clear(actions);
        if (!store.info.clientIdConfigured && !store.settings.msaClientId) {
          body.append(h('div.notice', ic('alert'), h('span', t('login.noClientId'))));
          actions.append(h('button.btn.ghost', { onclick: close }, t('common.cancel')),
            h('button.btn.primary', { onclick: () => { close(); location.hash = '#/settings'; } }, t('login.toSettings')));
          return;
        }
        if (error) body.append(h('div.notice', { style: { marginBottom: '14px' } }, ic('alert'), h('span', errorText(error))));
        const btn = h('button.btn.primary.ms-btn', { onclick: start },
          h('span.ms-logo', h('i', { style: { background: '#f25022' } }), h('i', { style: { background: '#7fba00' } }), h('i', { style: { background: '#00a4ef' } }), h('i', { style: { background: '#ffb900' } })),
          error ? t('login.retry') : t('login.button'));
        body.append(btn);
      }

      function setStep(step) {
        const index = STEPS.indexOf(step);
        clear(stepsEl);
        STEPS.forEach((s, i) => {
          const state = i < index ? 'done' : i === index ? 'active' : '';
          stepsEl.append(h(`div.step${state ? '.' + state : ''}`, h('div.s-dot', state === 'done' ? ic('check') : state === 'active' ? h('div.spinner', { style: { width: '14px', height: '14px', borderWidth: '2px' } }) : null), t(`login.step.${s}`)));
        });
      }

      async function start() {
        clear(body);
        clear(actions);
        body.append(h('p.muted.small', t('login.waiting')), stepsEl);
        setStep('browser');
        actions.append(h('button.btn.ghost', { onclick: () => call('cancel_login') }, t('login.cancel')));
        try {
          const account = await call('login');
          done = true;
          await store.refreshAccounts();
          store.avatars.delete(account.uuid);
          toast(t('login.done', { name: account.name }), '', 'good');
          close();
          resolve(true);
        } catch (e) {
          if (e.code === 'cancelled') showStart();
          else showStart(e);
        }
      }

      import('./api.js').then(({ on }) => { unlisten = on('auth-step', setStep); });
      showStart();
      return h('div',
        h('div.login-art', h('div.cube'), h('div.core')),
        h('h2', { style: { textAlign: 'center' } }, t('login.title')),
        h('p.muted', { style: { textAlign: 'center', marginTop: 0 } }, t('login.text')),
        body, actions);
    });
    const watcher = setInterval(() => {
      if (!document.querySelector('.login-art')) {
        clearInterval(watcher);
        unlisten?.();
        if (!done) {
          call('cancel_login').catch(() => {});
          resolve(false);
        }
      }
    }, 250);
    return close;
  });
}

export function renderMarkdown(text, openUrl) {
  // A small, safe subset: everything becomes text nodes; HTML is dropped; remote pictures are not loaded.
  const root = h('div.md');
  const source = (text || '').replace(/<[^>]*>/g, '').replace(/\r/g, '');
  const lines = source.split('\n');
  let list = null;
  let code = null;
  const inline = (str) => {
    const out = [];
    const re = /(!\[[^\]]*\]\([^)]*\))|(\[([^\]]+)\]\((https?:\/\/[^)\s]+)\))|(\*\*([^*]+)\*\*)|(`([^`]+)`)|(\*([^*]+)\*)|(_([^_]+)_)/g;
    let last = 0;
    let m;
    while ((m = re.exec(str))) {
      if (m.index > last) out.push(str.slice(last, m.index));
      if (m[1]) out.push(h('span.img-note', t('lib.imageRemoved')));
      else if (m[2]) out.push(h('a', { href: '#', onclick: (e) => { e.preventDefault(); openUrl(m[4]); } }, m[3]));
      else if (m[5]) out.push(h('strong', m[6]));
      else if (m[7]) out.push(h('code', m[8]));
      else if (m[9]) out.push(h('em', m[10]));
      else if (m[11]) out.push(h('em', m[12]));
      last = re.lastIndex;
    }
    if (last < str.length) out.push(str.slice(last));
    return out;
  };
  let para = [];
  const flush = () => { if (para.length) { root.append(h('p', inline(para.join(' ')))); para = []; } };
  for (const line of lines) {
    if (line.trim().startsWith('```')) {
      if (code) { root.append(h('pre', h('code', code.join('\n')))); code = null; } else { flush(); list = null; code = []; }
      continue;
    }
    if (code) { code.push(line); continue; }
    const heading = /^(#{1,4})\s+(.*)$/.exec(line);
    const item = /^\s*[-*+]\s+(.*)$/.exec(line);
    if (heading) { flush(); list = null; root.append(h(`h${Math.min(4, heading[1].length + 1)}`, inline(heading[2]))); }
    else if (item) { flush(); if (!list) { list = h('ul'); root.append(list); } list.append(h('li', inline(item[1]))); }
    else if (!line.trim()) { flush(); list = null; }
    else { list = null; para.push(line.trim()); }
  }
  flush();
  return root;
}
