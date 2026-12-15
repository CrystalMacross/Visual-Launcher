import { t } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, duration, ago } from '../ui.js';
import { instanceIcon, versionLabel, playButton, openCreateInstance, playInstance } from '../components.js';

export function heroCard(inst) {
  const bundled = inst.bundledActive && store.info.bundledVersion;
  return h('section.hero',
    h('div.hero-art', h('div.orb.a'), h('div.orb.b'), h('div.orb.c'), h('div.grid-lines')),
    h('div.hero-crystal', h('div.ring'), h('div.ring.r2'), h('div.cube'), h('div.cube.c2'), h('div.core')),
    h('div.hero-main',
      instanceIcon(inst),
      h('div', { style: { minWidth: 0 } },
        h('div.eyebrow', t('home.eyebrow')),
        h('div.hero-name', inst.name),
        h('div.row.wrap',
          h('span.chip', ic('cube'), versionLabel(inst)),
          inst.loaderVersion ? h('span.chip', `Loader ${inst.loaderVersion}`) : null,
          bundled ? h('span.chip.accent', ic('sparkles'), `CPVP Essentials ${store.info.bundledVersion}`) : null,
          inst.boostActive && store.info.boostVersion ? h('span.chip.cyan', ic('zap'), `CPVP Boost ${store.info.boostVersion}`) : null,
          inst.joinServer ? h('span.chip.cyan', ic('server'), inst.joinServer) : null),
        h('div.hero-stats',
          h('span', ic('clock'), inst.playTimeSecs ? `${t('stats.playtime')}: ${duration(inst.playTimeSecs)}` : t('stats.never')),
          inst.lastPlayed ? h('span', ic('calendar'), t('stats.last', { when: ago(inst.lastPlayed) })) : null))),
    playButton(inst));
}

function instanceCard(inst, selected) {
  const running = store.running.has(inst.id);
  return h(`div.inst-card${selected ? '.selected' : ''}`, {
    onclick: (e) => {
      if (e.target.closest('.quick')) return;
      location.hash = `#/instance/${inst.id}`;
    },
  },
  instanceIcon(inst),
  running ? h('span.live.chip.good', ic('dot'), t('play.running')) : h('button.quick', { title: t('play.play'), onclick: () => playInstance(inst) }, ic('play')),
  h('div', h('div.inst-card-name', inst.name), h('div.inst-card-sub', versionLabel(inst))),
  h('div.inst-card-sub', inst.playTimeSecs ? duration(inst.playTimeSecs) : t('stats.never')));
}

export function render(root) {
  const draw = () => {
    clear(root);
    const inst = store.selectedInstance();
    const account = store.account();
    root.append(h('div.page-head', h('div', h('h1', account ? t('home.welcome', { name: account.name }) : t('home.welcomeAnon')))));
    if (inst) root.append(heroCard(inst));

    const cards = h('div.inst-row');
    for (const i of store.instances.slice(0, 5)) cards.append(instanceCard(i, inst && i.id === inst.id));
    cards.append(h('button.inst-card.add', { onclick: () => openCreateInstance((created) => { location.hash = `#/instance/${created.id}`; }) }, h('div.plus', ic('plus')), t('home.new')));

    const modules = ['Crystal Optimizer', 'Anchor Optimizer', 'No Explosion Sounds', 'No Explosion Particles', 'Low Fire', 'No Fire', 'Low Shield', 'Motion Blur', 'Damage Tint', 'Totem Tweaks'];
    root.append(h('div.grid-2', { style: { marginTop: '8px' } },
      h('div',
        h('div.section-head', h('h2', t('home.instances')), h('button.btn.ghost.sm', { onclick: () => { location.hash = '#/instances'; } }, t('home.all'), ic('chevronRight'))),
        cards),
      h('div',
        h('div.section-head.blank', h('h2', ' ')),
        h('div.stack',
          store.info.bundledVersion ? h('div.card',
            h('div.card-title', ic('sparkles'), h('h3', t('home.essentials'))),
            h('p.muted.small', { style: { marginTop: 0 } }, t('home.essentialsText')),
            h('div.feature-list', modules.map((m) => h('div.feature', h('i'), m))),
            h('div.small.dim.row', t('home.essentialsKey'), h('span.kbd', t('home.rightShift')), h('span.kbd', '/cpvp'))) : null,
          h('div.card',
            h('div.privacy-mini', h('div.shield', ic('shield')),
              h('div', h('h3', t('home.privacyTitle')), h('p.muted.small', { style: { margin: '4px 0 8px' } }, t('home.privacyText')),
                h('button.btn.sm', { onclick: () => { location.hash = '#/privacy'; } }, t('home.privacyMore'), ic('chevronRight')))))))));
  };
  draw();
  return store.on((what) => {
    if (['instances', 'accounts', 'settings', 'running'].includes(what)) draw();
  });
}
