import { call } from '../api.js';
import { t } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, toast, toastError, confirmDialog, select, bytes } from '../ui.js';

export function render(root) {
  const info = store.info;
  const stats = h('div.stat-grid', [1, 2, 3, 4].map(() => h('div.stat.skeleton', { style: { minHeight: '68px' } })));
  const tokens = h('div.notice.info');

  const load = async () => {
    try {
      const o = await call('privacy_overview');
      clear(stats).append(
        h('div.stat', h('span', t('privacy.accounts')), h('b', String(o.accounts))),
        h('div.stat', h('span', t('privacy.instances')), h('b', String(o.instances))),
        h('div.stat', h('span', t('privacy.logs')), h('b', bytes(o.logsBytes))),
        h('div.stat', h('span', t('privacy.cache')), h('b', bytes(o.cacheBytes))));
      clear(tokens).append(ic(o.keychainPersistent ? 'lock' : 'alert'), h('span', h('b', `${t('privacy.tokens')}: `), o.keychainPersistent ? t('privacy.tokensKeychain') : t('privacy.tokensMemory')));
      tokens.className = o.keychainPersistent ? 'notice info' : 'notice';
    } catch (e) { toastError(e); }
  };

  const hosts = [
    ['Microsoft', 'login.microsoftonline.com', t('privacy.h.ms')],
    ['Xbox Live', 'user.auth.xboxlive.com, xsts.auth.xboxlive.com', t('privacy.h.xbox')],
    ['Mojang / Minecraft', 'api.minecraftservices.com, piston-meta.mojang.com, piston-data.mojang.com, launchermeta.mojang.com, libraries.minecraft.net, resources.download.minecraft.net, textures.minecraft.net', t('privacy.h.mc')],
    ['Fabric', 'meta.fabricmc.net, maven.fabricmc.net', t('privacy.h.fabric')],
    ['Modrinth', 'api.modrinth.com, cdn.modrinth.com', t('privacy.h.modrinth')],
  ];

  const erase = async (scope) => {
    const yes = await confirmDialog({
      title: t('privacy.eraseConfirmTitle'),
      text: scope === 'everything' ? t('privacy.eraseAllConfirm') : t('privacy.erasePersonalConfirm'),
      confirm: scope === 'everything' ? t('privacy.eraseAll') : t('privacy.erasePersonal'),
      danger: true,
    });
    if (!yes) return;
    try { await call('erase_data', { scope }); } catch (e) { toastError(e); }
  };

  root.append(
    h('div.page-head', h('div', h('div.eyebrow', 'DSGVO / GDPR'), h('h1', t('privacy.title')), h('p.muted', { style: { margin: '6px 0 0', maxWidth: '760px' } }, t('privacy.sub')))),
    h('div.promise', { style: { marginBottom: '18px' } },
      h('span.chip.good', ic('check'), t('privacy.promise1')), h('span.chip.good', ic('check'), t('privacy.promise2')),
      h('span.chip.good', ic('check'), t('privacy.promise3')), h('span.chip.good', ic('check'), t('privacy.promise4'))),
    h('div.stack',
      h('div.card',
        h('div.card-title', ic('server'), h('h3', t('privacy.stored'))),
        stats,
        h('p.muted.small', { style: { margin: '14px 0' } }, t('privacy.whatAccounts')),
        tokens),
      h('div.card',
        h('div.card-title', ic('globe'), h('h3', t('privacy.hosts'))),
        h('table.hosts',
          h('thead', h('tr', h('th', t('privacy.host')), h('th', t('privacy.purpose')))),
          h('tbody', hosts.map(([name, domains, purpose]) => h('tr', h('td', name), h('td', h('div', purpose), h('code', domains)))))),
        h('div.notice.info', { style: { marginTop: '14px' } }, ic('info'), h('span', t('privacy.ip', { v: info.version }))),
        h('div.notice', { style: { marginTop: '10px' } }, ic('eyeOff'), h('span', t('privacy.game')))),
      h('div.card',
        h('div.card-title', ic('shield'), h('h3', t('privacy.rights'))),
        h('div.setting', h('div.setting-text', h('div.setting-title', t('privacy.export')), h('div.setting-desc', t('privacy.exportDesc'))),
          h('div.setting-control', h('button.btn.primary', {
            onclick: async () => {
              try { const path = await call('export_data'); if (path) toast(t('privacy.exported', { path }), '', 'good', 8000); } catch (e) { toastError(e); }
            },
          }, ic('download'), t('privacy.export')))),
        h('div.setting', h('div.setting-text', h('div.setting-title', t('privacy.retention')), h('div.setting-desc', t('privacy.retentionDesc'))),
          h('div.setting-control',
            select([3, 7, 14, 30, 90].map((n) => ({ value: n, label: t('privacy.days', { n }) })), store.settings.logRetentionDays, async (v) => {
              try { await store.saveSettings({ logRetentionDays: +v }); load(); } catch (e) { toastError(e); }
            }),
            h('button.btn', { onclick: async () => { try { const n = await call('cleanup_logs'); toast(t('privacy.clearedLogs', { n }), '', 'good'); load(); } catch (e) { toastError(e); } } }, ic('trash'), t('privacy.clearLogs')))),
        h('div.setting', h('div.setting-text', h('div.setting-title', t('privacy.erasePersonal')), h('div.setting-desc', t('privacy.erasePersonalDesc'))),
          h('div.setting-control', h('button.btn.danger', { onclick: () => erase('personal') }, ic('user'), t('privacy.erasePersonal')))),
        h('div.setting', h('div.setting-text', h('div.setting-title', t('privacy.eraseAll')), h('div.setting-desc', t('privacy.eraseAllDesc'))),
          h('div.setting-control', h('button.btn.danger', { onclick: () => erase('everything') }, ic('trash'), t('privacy.eraseAll')))))));
  load();
}
