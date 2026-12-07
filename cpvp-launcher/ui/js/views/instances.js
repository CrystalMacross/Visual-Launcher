import { t } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, duration, ago } from '../ui.js';
import { instanceIcon, versionLabel, openCreateInstance, playInstance } from '../components.js';

export function render(root) {
  const draw = () => {
    clear(root);
    root.append(h('div.page-head',
      h('div', h('div.eyebrow', t(store.instances.length === 1 ? 'inst.countOne' : 'inst.countMany', { n: store.instances.length })), h('h1', t('inst.title')), h('p.muted', { style: { margin: '6px 0 0' } }, t('inst.sub'))),
      h('button.btn.primary', { onclick: () => openCreateInstance((i) => { location.hash = `#/instance/${i.id}`; }) }, ic('plus'), t('inst.new'))));
    const grid = h('div.inst-row', { style: { gridTemplateColumns: 'repeat(auto-fill, minmax(230px, 1fr))' } });
    for (const inst of store.instances) {
      const running = store.running.has(inst.id);
      grid.append(h('div.inst-card', { onclick: (e) => { if (!e.target.closest('.quick')) location.hash = `#/instance/${inst.id}`; } },
        instanceIcon(inst, 64),
        running ? h('span.live.chip.good', ic('dot'), t('play.running')) : h('button.quick', { title: t('play.play'), onclick: () => playInstance(inst) }, ic('play')),
        h('div', h('div.inst-card-name', inst.name), h('div.inst-card-sub', versionLabel(inst))),
        h('div.row.wrap',
          inst.bundledActive ? h('span.chip.accent', ic('sparkles'), 'CPVP Essentials') : null,
          h('span.chip', ic('clock'), inst.playTimeSecs ? duration(inst.playTimeSecs) : t('stats.never'))),
        inst.lastPlayed ? h('div.inst-card-sub', t('stats.last', { when: ago(inst.lastPlayed) })) : null));
    }
    grid.append(h('button.inst-card.add', { style: { minHeight: '190px' }, onclick: () => openCreateInstance((i) => { location.hash = `#/instance/${i.id}`; }) }, h('div.plus', ic('plus')), t('inst.new')));
    root.append(grid);
  };
  draw();
  return store.on((what) => { if (['instances', 'running'].includes(what)) draw(); });
}
