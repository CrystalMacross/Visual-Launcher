import { call } from '../api.js';
import { t, setLanguage } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, toast, toastError, segmented, select, toggle, mib, debounce } from '../ui.js';

function row(title, desc, control) {
  return h('div.setting', h('div.setting-text', h('div.setting-title', title), desc ? h('div.setting-desc', desc) : null), h('div.setting-control', control));
}

export function render(root, _params, app) {
  const s = store.settings;
  const info = store.info;
  const notify = debounce(() => toast(t('settings.saved'), '', 'good', 1500), 500);
  const save = async (patch) => {
    try { await store.saveSettings(patch); notify(); } catch (e) { toastError(e); }
  };

  const total = info.totalMemoryMb || 8192;
  const maxMem = Math.max(2048, Math.min(32768, Math.floor((total * 0.75) / 256) * 256));
  const memLabel = h('span.chip', mib(s.memoryMb));
  const mem = h('input', { type: 'range', min: 1024, max: maxMem, step: 256, value: s.memoryMb, style: { width: '240px' } });
  mem.addEventListener('input', () => { memLabel.textContent = mib(+mem.value); });
  mem.addEventListener('change', () => save({ memoryMb: +mem.value }));

  const jvm = h('textarea.input', { placeholder: '-XX:+UseStringDeduplication', value: s.jvmArgs });
  jvm.addEventListener('change', () => save({ jvmArgs: jvm.value }));

  const javaPath = h('input.input', { placeholder: info.os === 'windows' ? 'C:\\Program Files\\Java\\jdk-21\\bin\\javaw.exe' : '/usr/lib/jvm/java-21/bin/java', value: s.javaPath || '', style: { width: '360px' }, disabled: !s.javaPath });
  javaPath.addEventListener('change', () => save({ javaPath: javaPath.value.trim() || null }));
  const javaMode = segmented([{ value: 'auto', label: t('common.default') }, { value: 'custom', label: 'Custom' }], s.javaPath ? 'custom' : 'auto', (v) => {
    javaPath.disabled = v === 'auto';
    if (v === 'auto') { javaPath.value = ''; save({ javaPath: null }); } else javaPath.focus();
  });

  const clientId = h('input.input', { placeholder: '00000000-0000-0000-0000-000000000000', value: s.msaClientId, style: { width: '340px', fontFamily: 'var(--mono)', fontSize: '12.5px' } });
  clientId.addEventListener('change', async () => {
    const id = clientId.value.trim();
    if (id && !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
      toast(t('settings.clientIdInvalid'), '', 'bad');
      clientId.value = store.settings.msaClientId || '';
      return;
    }
    await save({ msaClientId: id });
    store.info = await call('app_info').catch(() => store.info);
  });

  const downloads = h('input.input', { type: 'number', min: 1, max: 64, value: s.concurrentDownloads, style: { width: '90px' } });
  downloads.addEventListener('change', () => save({ concurrentDownloads: Math.max(1, Math.min(64, +downloads.value || 32)) }));

  root.append(
    h('div.page-head', h('div', h('div.eyebrow', `CPVP Launcher ${info.version}`), h('h1', t('settings.title')))),
    h('div.stack',
      h('div.card',
        h('div.card-title', ic('sliders'), h('h3', t('settings.general'))),
        row(t('settings.language'), null, select([{ value: 'auto', label: t('settings.languageAuto') }, { value: 'de', label: 'Deutsch' }, { value: 'en', label: 'English' }], s.language, async (v) => {
          await save({ language: v });
          setLanguage(v);
          app.rerender();
        })),
        row(t('settings.after'), t('settings.afterDesc'), select(['keep', 'minimize', 'close'].map((v) => ({ value: v, label: t(`settings.after.${v}`) })), s.afterLaunch, (v) => save({ afterLaunch: v }))),
        row(t('settings.effects'), t('settings.effectsDesc'), segmented(['full', 'reduced', 'off'].map((v) => ({ value: v, label: t(`settings.effects.${v}`) })), s.effects, (v) => { app.bg.setLevel(v); save({ effects: v }); })),
        row(t('settings.images'), t('settings.imagesDesc'), toggle(s.modrinthImages, (on) => save({ modrinthImages: on })))),
      h('div.card',
        h('div.card-title', ic('cpu'), h('h3', t('settings.performance'))),
        row(t('settings.memory'), t('settings.memoryDesc', { total: mib(total) }), h('div.row', mem, memLabel)),
        row(t('set.gc'), t('set.gcDesc'), select([{ value: 'g1', label: 'G1' }, { value: 'zgc', label: 'ZGC (Generational)' }], s.gc, (v) => save({ gc: v }))),
        row(t('settings.fast'), t('settings.fastDesc'), toggle(s.fastStart, (on) => save({ fastStart: on }))),
        // both only exist on Windows
        info.os === 'windows' ? row(t('fps.gpu'), t('fps.gpuDesc'), toggle(s.highPerformanceGpu, (on) => save({ highPerformanceGpu: on }))) : null,
        info.os === 'windows' ? row(t('fps.priority'), t('fps.priorityDesc'), toggle(s.gamePriority, (on) => save({ gamePriority: on }))) : null,
        row(t('settings.downloads'), null, downloads),
        h('div.field', { style: { marginTop: '8px' } }, h('label.field-label', t('settings.jvm')), jvm)),
      h('div.card',
        h('div.card-title', ic('cube'), h('h3', t('settings.java'))),
        row(t('settings.java'), info.javaSupported ? t('settings.javaDesc') : t('err.java.unsupported'), javaMode),
        h('div.field', h('label.field-label', t('settings.javaPath')), javaPath)),
      h('div.card',
        h('div.card-title', ic('key'), h('h3', t('settings.ms'))),
        info.clientIdBuiltin ? null : h('div.notice', { style: { marginBottom: '12px' } }, ic('info'), h('span', t('settings.clientIdMissing'))),
        row(t('settings.clientId'), info.clientIdBuiltin ? t('settings.clientIdBuiltin') : null, clientId)),
      h('div.card',
        h('div.card-title', ic('info'), h('h3', t('settings.about'))),
        row(t('settings.version', { v: info.version }), t('settings.licenses'), h('div.row.wrap', h('span.chip.accent', ic('sparkles'), info.bundledVersion ? `CPVP Essentials ${info.bundledVersion}` : 'CPVP Essentials –'), h('span.chip.cyan', ic('zap'), info.boostVersion ? `CPVP Boost ${info.boostVersion}` : 'CPVP Boost –'))),
        row(t('settings.dataDir'), info.dataDir, h('button.btn', { onclick: () => call('open_folder', { folder: 'data' }).catch(toastError) }, ic('folder'), t('settings.open'))))));
}
