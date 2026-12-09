import { call, on } from '../api.js';
import { t, errorText } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, toast, toastError, modal, menu, confirmDialog, segmented, select, toggle, letter, bytes, mib, debounce } from '../ui.js';
import { instanceIcon, versionLabel, playButton, progressText } from '../components.js';
import { PRESET_NAMES } from '../icons.js';
import { essentialsTab, ESSENTIALS_AVAILABLE } from '../essentials.js';

const KINDS = { mods: 'mod', resourcepacks: 'resourcePack', shaders: 'shaderPack' };
const FOLDERS = { mod: 'mods', resourcePack: 'resourcepacks', shaderPack: 'shaderpacks' };

export async function saveInstance(id, patch) {
  const current = store.instance(id);
  const updated = await call('update_instance', { instance: { ...current, ...patch } });
  const index = store.instances.findIndex((i) => i.id === id);
  if (index >= 0) store.instances[index] = updated;
  store.emit('instances');
  return updated;
}

export function showImportResults(results, inst) {
  const ok = results.filter((r) => r.storedAs);
  const failed = results.filter((r) => r.error);
  if (ok.length === 1) toast(t('content.addedAs', { file: ok[0].storedAs, kind: t(`kind.${ok[0].kind}`) }), inst.name, 'good');
  else if (ok.length > 1) toast(t('content.added', { n: ok.length }), inst.name, 'good');
  for (const r of ok.filter((r) => r.warning)) toast(r.storedAs, t(`warn.${r.warning}`), 'warn', 7000);
  for (const r of failed) toast(t('content.failed', { file: r.source }), errorText({ code: r.error }), 'bad', 7000);
  if (ok.length) store.emit('content', inst.id);
}

export function openIconDialog(inst) {
  modal((close) => {
    const grid = h('div.icon-grid');
    for (const preset of PRESET_NAMES) {
      grid.append(h(`button${inst.icon === preset ? '.on' : ''}`, {
        type: 'button',
        onclick: async () => {
          try {
            await call('set_instance_preset', { id: inst.id, preset });
            await store.refreshInstances();
            close();
          } catch (e) { toastError(e); }
        },
      }, instanceIcon({ icon: preset })));
    }
    return h('div.stack',
      h('h2', t('inst.changeIcon')),
      h('div.row', { style: { gap: '18px', alignItems: 'center' } },
        instanceIcon(inst, 96),
        h('div.stack', { style: { gap: '8px', flex: 1 } },
          h('button.btn.primary', {
            style: { alignSelf: 'flex-start' },
            onclick: async () => {
              try {
                const updated = await call('pick_instance_icon', { id: inst.id });
                if (updated) { await store.refreshInstances(); close(); }
              } catch (e) { toastError(e); }
            },
          }, ic('upload'), t('inst.uploadIcon')),
          h('div.field-hint', t('inst.iconHint')))),
      h('div.field-label', t('inst.presets')),
      grid);
  }, { wide: true });
}

function sourceBadge(item) {
  if (item.source === 'bundled') return h('span.chip.accent', ic('sparkles'), t('content.builtin'));
  if (item.source === 'modrinth') return h('span.chip.good', 'Modrinth');
  return h('span.chip', ic('upload'), t('content.upload.badge'));
}

function itemIcon(item) {
  const box = h('div.item-icon', letter(item.name));
  const set = (src) => { clear(box).append(h('img', { src, alt: '' })); };
  // the logo from inside the file first, then the real one from Modrinth as soon as it is there
  if (item.icon) set(item.icon);
  if (item.iconUrl) store.modrinthImage(item.iconUrl).then(set).catch(() => {});
  return box;
}

function contentTab(body, inst, kind) {
  let items = [];
  let filter = '';
  const list = h('div.list');
  const search = h('input.input', { placeholder: t('content.filter'), oninput: () => { filter = search.value.toLowerCase(); draw(); } });
  const toolbar = h('div.row', { style: { marginBottom: '14px' } },
    h('div.search', { style: { flex: 1, maxWidth: '360px' } }, ic('search'), search),
    h('div.spacer'),
    h('button.btn', { onclick: () => call('open_folder', { folder: FOLDERS[kind], id: inst.id }).catch(toastError) }, ic('folder')),
    h('button.btn', { onclick: () => { location.hash = `#/library/${kind === 'mod' ? 'mod' : kind === 'resourcePack' ? 'resourcepack' : 'shader'}/${inst.id}`; } }, ic('library'), t('content.browse')),
    h('button.btn.primary', {
      onclick: async () => {
        try { showImportResults(await call('pick_content', { id: inst.id }), inst); } catch (e) { toastError(e); }
      },
    }, ic('upload'), t('content.upload')));
  body.append(toolbar, list);

  let identified = false;
  async function load() {
    try { items = await call('list_content', { id: inst.id, kind }); } catch (e) { toastError(e); items = []; }
    draw();
    // Files that did not come from the library (uploads, files copied by hand) are looked up on Modrinth by
    // their hash once, so they get their project and logo too.
    if (!identified) {
      identified = true;
      call('mr_identify', { instanceId: inst.id, kind }).then((found) => { if (found > 0) load(); }).catch(() => {});
    }
  }

  function draw() {
    clear(list);
    const visible = items.filter((i) => !filter || `${i.name} ${i.file} ${i.description || ''}`.toLowerCase().includes(filter));
    if (!visible.length) {
      list.append(h('div.empty', h('div.big-icon', ic('upload')), h('h3', t('content.emptyTitle')), h('div.small', { style: { maxWidth: '460px' } }, t('content.emptyText'))));
      return;
    }
    visible.forEach((item, index) => {
      const current = store.instance(inst.id) || inst;
      const bundled = item.source === 'bundled';
      // the two built-in mods are switched per instance: CPVP Boost (fpsBoost) and CPVP Essentials (cpvpEssentials)
      const builtinKey = item.modId === 'cpvpboost' || item.file.startsWith('cpvp-boost-') ? 'fpsBoost' : 'cpvpEssentials';
      const enabled = bundled ? current[builtinKey] : item.enabled;
      const row = h(`div.item${enabled ? '' : '.off'}`, { style: { animationDelay: `${Math.min(index, 12) * 25}ms` } },
        itemIcon(item),
        h('div.item-main',
          h('div.item-title', h('span', item.name), item.version ? h('span.v', item.version) : null),
          h('div.item-desc', bundled ? t('content.builtinHint') : item.description || `${item.file} · ${bytes(item.size)}`)),
        h('div.item-actions',
          sourceBadge(item),
          toggle(enabled, async (on, input) => {
            try {
              if (bundled) await saveInstance(inst.id, { [builtinKey]: on });
              else await call('toggle_content', { id: inst.id, kind, file: item.file, enabled: on });
              await load();
            } catch (e) { input.checked = !on; toastError(e); }
          }),
          bundled ? null : h('button.btn.ghost.sm.icon', {
            title: t('content.remove'),
            onclick: async () => {
              const yes = await confirmDialog({ title: t('content.remove'), text: t('content.removeConfirm', { name: item.name }), confirm: t('content.remove'), danger: true });
              if (!yes) return;
              try { await call('remove_content', { id: inst.id, kind, file: item.file }); await load(); } catch (e) { toastError(e); }
            },
          }, ic('trash'))));
      list.append(row);
    });
  }

  load();
  return store.on((what, detail) => { if (what === 'content' && detail === inst.id) load(); });
}

function settingRow(title, desc, control) {
  return h('div.setting', h('div.setting-text', h('div.setting-title', title), desc ? h('div.setting-desc', desc) : null), h('div.setting-control', control));
}

function settingsTab(body, inst) {
  const save = async (patch) => {
    try { await saveInstance(inst.id, patch); toast(t('set.saved'), '', 'good', 1600); } catch (e) { toastError(e); }
  };
  const current = () => store.instance(inst.id) || inst;
  const total = store.info.totalMemoryMb || 8192;
  const maxMem = Math.max(2048, Math.min(32768, Math.floor((total * 0.75) / 256) * 256));

  // version
  const versionSelect = h('select.input', { style: { width: '170px' } }, h('option', { value: inst.gameVersion }, inst.gameVersion));
  call('game_versions', { snapshots: false }).then((versions) => {
    clear(versionSelect);
    for (const v of versions.filter((v) => inst.loader !== 'fabric' || v.fabric)) versionSelect.append(h('option', { value: v.id, selected: v.id === inst.gameVersion }, v.id));
  }).catch(() => {});
  versionSelect.addEventListener('change', () => save({ gameVersion: versionSelect.value, loaderVersion: null }));

  // memory
  const useDefault = current().memoryMb == null;
  const memValue = h('span.chip', mib(current().memoryMb || store.settings.memoryMb));
  const range = h('input', { type: 'range', min: 1024, max: maxMem, step: 256, value: current().memoryMb || store.settings.memoryMb, disabled: useDefault, style: { width: '220px' } });
  range.addEventListener('input', () => { memValue.textContent = mib(+range.value); });
  range.addEventListener('change', () => save({ memoryMb: +range.value }));
  const memDefault = h('label.row.small.dim', h('input', {
    type: 'checkbox', checked: useDefault,
    onchange: (e) => { range.disabled = e.target.checked; save({ memoryMb: e.target.checked ? null : +range.value }); },
  }), t('set.memoryDefault', { mb: mib(store.settings.memoryMb) }));

  const width = h('input.input', { type: 'number', min: 320, max: 7680, placeholder: '854', value: current().width ?? '', style: { width: '96px' } });
  const height = h('input.input', { type: 'number', min: 240, max: 4320, placeholder: '480', value: current().height ?? '', style: { width: '96px' } });
  const saveRes = () => save({ width: width.value ? +width.value : null, height: height.value ? +height.value : null });
  width.addEventListener('change', saveRes);
  height.addEventListener('change', saveRes);

  const server = h('input.input', { placeholder: 'play.example.net', value: current().joinServer || '', style: { width: '240px' } });
  server.addEventListener('change', () => save({ joinServer: server.value.trim() || null }));
  const jvm = h('textarea.input', { placeholder: '-XX:+UseStringDeduplication', value: current().jvmArgs || '' });
  jvm.addEventListener('change', () => save({ jvmArgs: jvm.value.trim() || null }));

  // FPS boost: the built-in CPVP Boost (with its live switches) and the graphics preset
  const boostSwitches = h('div.boost-switches');
  const BOOST = [['entityCulling', 'fps.entityCulling', 'fps.entityCullingDesc'], ['particleCulling', 'fps.particleCulling', 'fps.particleCullingDesc'], ['fastChunkRendering', 'fps.fastChunks', 'fps.fastChunksDesc']];
  const drawBoost = (values) => {
    clear(boostSwitches);
    for (const [key, title, desc] of BOOST) {
      boostSwitches.append(settingRow(t(title), t(desc), toggle(values[key] !== false, async (on) => {
        try { await call('save_boost_settings', { id: inst.id, changes: { [key]: on } }); toast(t('set.saved'), t('fps.live'), 'good', 1800); } catch (e) { toastError(e); }
      })));
    }
  };
  const loadBoost = () => call('boost_settings', { id: inst.id }).then(drawBoost).catch(() => {});
  boostSwitches.hidden = !current().fpsBoost;
  if (inst.supportsBoost && current().fpsBoost) loadBoost();
  const boostVersion = store.info.boostVersion ? ` ${store.info.boostVersion}` : '';
  const fpsCard = inst.loader !== 'fabric' ? null : h('div.card', { style: { borderColor: 'rgba(54,214,255,.28)' } },
    h('div.card-title', ic('zap'), h('h3', t('fps.title'))),
    inst.supportsBoost ? settingRow(`${t('fps.boost')}${boostVersion}`, t('fps.boostDesc'), toggle(current().fpsBoost, async (on) => {
      await save({ fpsBoost: on });
      boostSwitches.hidden = !on;
      if (on) loadBoost();
    })) : null,
    inst.supportsBoost ? boostSwitches : null,
    settingRow(t('fps.options'), t('fps.optionsDesc'), h('button.btn', {
      onclick: async () => {
        try {
          const n = await call('apply_fps_options', { id: inst.id });
          toast(n ? t('fps.applied', { n }) : t('fps.appliedNone'), inst.name, 'good');
        } catch (e) { toastError(e); }
      },
    }, ic('zap'), t('fps.apply'))));

  body.append(h('div.stack',
    fpsCard,
    h('div.card',
      h('div.card-title', ic('cube'), h('h3', t('set.version'))),
      settingRow('Minecraft', t('set.versionDesc'), versionSelect),
      settingRow(t('set.loader'), null, h('span.chip', inst.loader === 'fabric' ? `Fabric ${inst.loaderVersion || ''}` : 'Vanilla')),
      settingRow(t('set.essentials'), inst.supportsBundled ? t('set.essentialsDesc') : t('set.essentialsNa', { version: (store.info.bundledGameVersions || [store.info.bundledGameVersion]).join(' / ') }),
        toggle(current().cpvpEssentials && inst.supportsBundled, (on) => save({ cpvpEssentials: on }), { disabled: !inst.supportsBundled }))),
    h('div.card',
      h('div.card-title', ic('cpu'), h('h3', t('settings.performance'))),
      settingRow(t('set.memory'), t('set.memoryDesc'), h('div.stack', { style: { gap: '8px', alignItems: 'flex-end' } }, h('div.row', range, memValue), memDefault)),
      settingRow(t('set.gc'), t('set.gcDesc'), select([{ value: '', label: t('common.default') }, { value: 'g1', label: 'G1' }, { value: 'zgc', label: 'ZGC (Generational)' }], current().gc || '', (v) => save({ gc: v || null }), '')),
      settingRow(t('set.resolution'), t('set.resolutionDesc'), h('div.row', width, h('span.dim', '×'), height)),
      settingRow(t('set.server'), t('set.serverDesc'), server)),
    h('div.card',
      h('div.card-title', ic('terminal'), h('h3', t('set.jvm'))),
      h('div.field-hint', { style: { marginBottom: '10px' } }, t('set.jvmDesc')), jvm,
      settingRow(t('inst.repair'), t('set.repairDesc'), h('button.btn', { onclick: () => call('repair_instance', { id: inst.id }).then(() => toast(t('inst.repair'), t('play.preparing'))).catch(toastError) }, ic('wrench'), t('inst.repair')))),
    h('div.card', { style: { borderColor: 'rgba(255,92,122,.25)' } },
      h('div.card-title', ic('alert'), h('h3', t('set.danger'))),
      settingRow(t('inst.delete'), t('set.deleteDesc'), h('button.btn.danger', { onclick: () => deleteInstance(inst) }, ic('trash'), t('inst.delete'))))));
}

async function deleteInstance(inst) {
  const yes = await confirmDialog({ title: t('del.title'), text: t('del.text', { name: inst.name }), confirm: t('del.confirm'), danger: true });
  if (!yes) return;
  try {
    await call('delete_instance', { id: inst.id });
    await store.refreshInstances();
    location.hash = '#/instances';
  } catch (e) { toastError(e); }
}

function lineClass(line) {
  if (/\/(ERROR|FATAL)\]|Exception|^\s+at /.test(line.line)) return 'l-error';
  if (/\/WARN\]/.test(line.line)) return 'l-warn';
  if (line.error) return 'l-warn';
  return 'l-info';
}

function consoleTab(body, inst) {
  let auto = true;
  const box = h('div.console');
  const draw = () => {
    clear(box);
    const lines = store.log(inst.id);
    if (!lines.length) { box.append(h('div.l-dim', t('console.empty'))); return; }
    const frag = document.createDocumentFragment();
    for (const line of lines.slice(-3000)) frag.append(h(`div.${lineClass(line)}`, line.line));
    box.append(frag);
    if (auto) box.scrollTop = box.scrollHeight;
  };
  const exit = store.exits.get(inst.id);
  body.append(h('div.row', { style: { marginBottom: '12px' } },
    h('label.row.small.dim', toggle(true, (on) => { auto = on; }), t('console.auto')),
    h('div.spacer'),
    exit?.crashReport ? h('button.btn.danger.sm', { onclick: () => call('open_folder', { folder: 'crashReports', id: inst.id }).catch(toastError) }, ic('alert'), t('console.crash')) : null,
    h('button.btn.sm', { onclick: () => call('open_folder', { folder: 'instance', id: inst.id }).catch(toastError) }, ic('folder'), t('console.logs')),
    h('button.btn.sm', { onclick: () => { navigator.clipboard.writeText(store.log(inst.id).map((l) => l.line).join('\n')).then(() => toast(t('console.copied'), '', 'good', 1800)); } }, ic('copy'), t('console.copy'))), box);
  call('game_log', { id: inst.id }).then((lines) => { if (lines.length && !store.log(inst.id).length) { store.logs.set(inst.id, lines); draw(); } }).catch(() => {});
  draw();
  return store.on((what, detail) => { if (what === 'log' && detail === inst.id) draw(); });
}

export function render(root, params) {
  const id = params[0];
  let tab = params[1] || 'mods';
  let cleanup = null;
  let offStore = null;

  const draw = () => {
    cleanup?.();
    cleanup = null;
    clear(root);
    const inst = store.instance(id);
    if (!inst) {
      root.append(h('div.empty', h('h3', t('err.instance.missing')), h('button.btn', { onclick: () => { location.hash = '#/instances'; } }, t('inst.back'))));
      return;
    }
    const iconEl = instanceIcon(inst);
    iconEl.append(h('div.icon-edit', ic('camera')));
    iconEl.title = t('inst.changeIcon');
    iconEl.addEventListener('click', () => openIconDialog(inst));
    iconEl.id = 'instance-icon-target';
    iconEl.dataset.icon = `${inst.icon}${inst.iconData?.length || 0}`;

    const name = h('input.name-input', { value: inst.name, maxlength: 48, spellcheck: false });
    const saveName = async () => { if (name.value.trim() && name.value.trim() !== inst.name) await saveInstance(id, { name: name.value.trim() }).catch(toastError); };
    name.addEventListener('keydown', (e) => { if (e.key === 'Enter') name.blur(); });
    name.addEventListener('blur', saveName);

    const more = h('button.btn.icon', { title: '…' }, ic('more'));
    more.addEventListener('click', () => menu(more, [
      { icon: 'folder', text: t('inst.folder'), onClick: () => call('open_folder', { folder: 'instance', id }).catch(toastError) },
      { icon: 'image', text: t('inst.changeIcon'), onClick: () => openIconDialog(inst) },
      { icon: 'copy', text: t('inst.duplicate'), onClick: async () => { try { const c = await call('duplicate_instance', { id }); await store.refreshInstances(); location.hash = `#/instance/${c.id}`; } catch (e) { toastError(e); } } },
      { icon: 'wrench', text: t('inst.repair'), onClick: () => call('repair_instance', { id }).catch(toastError) },
      '-',
      { icon: 'trash', text: t('inst.delete'), danger: true, onClick: () => deleteInstance(inst) },
    ], { align: 'right' }));

    const progress = store.progress.get(id);
    root.append(
      h('button.back', { onclick: () => { location.hash = '#/instances'; } }, ic('chevronLeft'), t('inst.back')),
      h('div.inst-head',
        iconEl,
        h('div', { style: { flex: 1, minWidth: 0 } },
          name,
          h('div.row.wrap', { style: { marginTop: '8px' } },
            h('span.chip', ic('cube'), versionLabel(inst)),
            inst.bundledActive ? h('span.chip.accent', ic('sparkles'), `CPVP Essentials ${store.info.bundledVersion}`) : null,
            inst.boostActive && store.info.boostVersion ? h('span.chip.cyan', ic('zap'), `CPVP Boost ${store.info.boostVersion}`) : null,
            progress ? h('span.chip.cyan', progressText(progress)) : null)),
        h('div.row', more, h('div', { style: { minWidth: '200px' } }, playButton(inst, { compact: true })))));

    const body = h('div');
    if (tab === 'essentials' && !ESSENTIALS_AVAILABLE(inst)) tab = 'mods';
    const tabs = segmented([
      ...(ESSENTIALS_AVAILABLE(inst) ? [{ value: 'essentials', label: 'CPVP Essentials', icon: 'sparkles' }] : []),
      { value: 'mods', label: t('tab.mods'), icon: 'package' },
      { value: 'resourcepacks', label: t('tab.resourcepacks'), icon: 'palette' },
      { value: 'shaders', label: t('tab.shaders'), icon: 'sun' },
      { value: 'settings', label: t('tab.settings'), icon: 'sliders' },
      { value: 'console', label: t('tab.console'), icon: 'terminal' },
    ], tab, (value) => {
      tab = value;
      history.replaceState(null, '', `#/instance/${id}/${tab}`);
      showTab();
    });
    root.append(h('div.tabbar', tabs), body);

    function showTab() {
      cleanup?.();
      cleanup = null;
      clear(body);
      const current = store.instance(id);
      if (KINDS[tab]) cleanup = contentTab(body, current, KINDS[tab]);
      else if (tab === 'settings') settingsTab(body, current);
      else if (tab === 'essentials') cleanup = essentialsTab(body, current);
      else cleanup = consoleTab(body, current);
    }
    showTab();
  };
  draw();
  const redrawHeader = debounce(() => {
    // keep the tab content (and what the user typed); only the header changes
    const inst = store.instance(id);
    if (!inst) return draw();
    const head = root.querySelector('.inst-head');
    if (!head || document.activeElement?.closest('.setting, .name-input')) return;
    const chips = head.querySelector('.row.wrap');
    const progress = store.progress.get(id);
    if (chips) {
      clear(chips).append(h('span.chip', ic('cube'), versionLabel(inst)),
        inst.bundledActive ? h('span.chip.accent', ic('sparkles'), `CPVP Essentials ${store.info.bundledVersion}`) : null,
        inst.boostActive && store.info.boostVersion ? h('span.chip.cyan', ic('zap'), `CPVP Boost ${store.info.boostVersion}`) : null,
        progress ? h('span.chip.cyan', progressText(progress)) : null);
    }
    const iconEl = head.querySelector('.inst-icon');
    if (iconEl && (iconEl.dataset.icon !== `${inst.icon}${inst.iconData?.length || 0}`)) {
      const fresh = instanceIcon(inst);
      fresh.append(h('div.icon-edit', ic('camera')));
      fresh.id = 'instance-icon-target';
      fresh.dataset.icon = `${inst.icon}${inst.iconData?.length || 0}`;
      fresh.addEventListener('click', () => openIconDialog(inst));
      iconEl.replaceWith(fresh);
    }
  }, 60);
  offStore = store.on((what) => { if (['instances', 'progress'].includes(what)) redrawHeader(); });
  return () => { cleanup?.(); offStore?.(); };
}
