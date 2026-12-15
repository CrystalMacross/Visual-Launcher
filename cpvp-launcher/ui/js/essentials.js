// The "CPVP Essentials" tab: the mod's settings, edited from the launcher. The mod applies changes within about a
// second, also while the game runs. Labels are the mod's own texts.

import { call } from './api.js';
import { getLanguage, t } from './i18n.js';
import { store } from './store.js';
import { h, ic, clear, toggle, toastError, debounce } from './ui.js';
import { presetIcon } from './icons.js';

const HIT_COLORS = [0xff0000, 0xff4fa3, 0xff8a00, 0xffe600, 0x39ff6a, 0x22d3ee, 0x7c5cff, 0xffffff];

const L = (de, en) => ({ de, en });

/** Modules in the same order as in the mod, with their master switch and settings. */
const MODULES = [
  { key: 'crystalOptimizer', icon: 'crystal', def: true, name: 'Crystal Optimizer',
    desc: L('Geschlagene Kristalle verschwinden sofort statt erst nach der Antwort vom Server, den nächsten kannst du direkt setzen. Crystal PvP fühlt sich an wie 0 Ping.', 'Crystals you hit vanish instantly instead of a round trip to the server later, so the next one goes down right away. Crystal PvP feels like 0 ping.'),
    settings: [{ key: 'crystalGhostProtection', type: 'bool', def: true, label: L('Schutz vor Geister-Kristallen', 'Ghost crystal protection') }] },
  { key: 'anchorOptimizer', icon: 'anchor', def: true, name: 'Anchor Optimizer',
    desc: L('Seelenanker explodieren bei dir genau in dem Moment, in dem du klickst, den nächsten Anker kannst du direkt setzen.', 'Respawn anchors blow up on your screen the moment you click them, so the next anchor goes down right away.'),
    settings: [] },
  { key: 'noExplosionSounds', icon: 'obsidian', def: true, name: 'No Explosion Sounds',
    desc: L('Schaltet den lauten Explosionssound von End-Kristallen, Seelenankern und TNT stumm oder macht ihn leiser.', 'Mutes or quiets the loud explosion sound of end crystals, respawn anchors and TNT.'),
    settings: [{ key: 'explosionVolume', type: 'int', min: 0, max: 100, def: 0, label: L('Explosionslautstärke', 'Explosion volume'), zero: L('Stumm', 'Muted') }] },
  { key: 'lowFire', icon: 'flame', def: true, name: 'Low Fire',
    desc: L('Schiebt das Feuer auf dem Bildschirm nach unten und macht es durchsichtig.', 'Moves the burning overlay down and makes it see-through.'),
    settings: [
      { key: 'fireLowering', type: 'int', min: 0, max: 100, def: 60, label: L('Feuer absenken um', 'Lower fire by') },
      { key: 'fireOpacity', type: 'int', min: 10, max: 100, def: 75, label: L('Deckkraft des Feuers', 'Fire opacity') }] },
  { key: 'lowShield', icon: 'shield', def: true, name: 'Low Shield',
    desc: L('Hält dein Schild in der Ego-Perspektive tiefer, damit es nicht die Bildschirmmitte verdeckt und du dein Ziel beim Blocken siehst.', 'Holds your shield lower in first person, so it no longer covers the middle of the screen while you block.'),
    settings: [{ key: 'shieldLowering', type: 'int', min: 0, max: 100, def: 50, label: L('Schild absenken um', 'Lower shield by') }] },
  { key: 'noExplosionParticles', icon: 'crystal', def: true, name: 'No Explosion Particles',
    desc: L('Entfernt die großen Explosionswolken von Kristallen und Ankern. Freie Sicht und mehr FPS.', 'Removes the big explosion clouds of crystals and anchors. Clear view and more FPS.'),
    settings: [{ key: 'hideExplosionDebris', type: 'bool', def: true, label: L('Explosionsrauch & Trümmer ausblenden', 'Hide explosion smoke & debris') }] },
  { key: 'noFire', icon: 'shield', def: false, name: 'No Fire',
    desc: L('Blendet das Feuer auf deinem Bildschirm komplett aus.', 'Hides the fire overlay on your screen completely.'),
    settings: [{ key: 'hideEntityFire', type: 'bool', def: false, label: L('Feuer auf Spielern & Mobs ausblenden', 'Hide fire on players & mobs') }] },
  { key: 'motionBlur', icon: 'pearl', def: false, name: 'Motion Blur',
    desc: L('Weiche Bewegungsunschärfe, wenn du die Kamera bewegst – ganz ohne Shader.', 'Smooth motion blur when you move the camera – no shaders needed.'),
    settings: [{ key: 'motionBlurStrength', type: 'int', min: 5, max: 100, def: 45, label: L('Stärke', 'Blur strength') }] },
  { key: 'damageTint', icon: 'sword', def: true, name: 'Damage Tint',
    desc: L('Färbt das rote Aufblitzen getroffener Spieler und Mobs in deiner Wunschfarbe. Keine rote Vignette am Bildschirmrand.', 'Recolours the red flash of players and mobs that get hit. No red vignette around the screen.'),
    settings: [
      { key: 'hitColor', type: 'color', def: 0xff0000, label: L('Trefferfarbe', 'Hit colour') },
      { key: 'hitStrength', type: 'int', min: 0, max: 100, def: 40, label: L('Stärke der Trefferfarbe', 'Hit colour strength') }] },
  { key: 'totemTweaks', icon: 'totem', def: true, name: 'Totem Tweaks',
    desc: L('Kleinere oder keine Pop-Animation, weniger Partikel, Sound aus und ein Pop-Zähler im Chat.', 'Smaller or no pop animation, fewer particles, no sound and a pop counter in chat.'),
    settings: [
      { key: 'totemAnimation', type: 'bool', def: true, label: L('Pop-Animation', 'Pop animation') },
      { key: 'totemAnimationScale', type: 'int', min: 10, max: 100, def: 55, label: L('Größe der Animation', 'Animation size'), onlyIf: 'totemAnimation' },
      { key: 'totemParticles', type: 'bool', def: true, label: L('Pop-Partikel', 'Pop particles') },
      { key: 'totemParticleAmount', type: 'int', min: 5, max: 100, def: 60, label: L('Partikelmenge', 'Particle amount'), onlyIf: 'totemParticles' },
      { key: 'totemSound', type: 'bool', def: true, label: L('Pop-Sound', 'Pop sound') },
      { key: 'popCounter', type: 'bool', def: true, label: L('Pop-Zähler im Chat', 'Pop counter in chat') }] },
];

const text = (l) => l[getLanguage()] || l.en;
const hex = (rgb) => `#${rgb.toString(16).padStart(6, '0')}`;

export function essentialsTab(body, inst) {
  let values = {};
  let pending = {};
  const value = (key, def) => (key in values ? values[key] : def);
  const flush = debounce(async () => {
    const changes = pending;
    pending = {};
    try {
      values = await call('save_essentials_settings', { id: inst.id, changes });
    } catch (e) { toastError(e); }
  }, 250);
  const set = (key, v) => { values[key] = v; pending[key] = v; flush(); };

  const grid = h('div.ess-grid');
  body.append(
    h('div.notice.info', { style: { marginBottom: '14px' } }, ic('sparkles'),
      h('span', t('ess.hint'))),
    grid);

  function settingRow(s, enabled, redraw) {
    if (s.onlyIf && !value(s.onlyIf, true)) return null;
    if (s.type === 'bool') {
      return h('div.ess-row', h('span', text(s.label)), toggle(value(s.key, s.def), (on) => { set(s.key, on); redraw(); }, { disabled: !enabled }));
    }
    if (s.type === 'int') {
      const shown = h('span.ess-value');
      const show = (v) => { shown.textContent = v === 0 && s.zero ? text(s.zero) : `${v} %`; };
      const range = h('input', { type: 'range', min: s.min, max: s.max, value: value(s.key, s.def), disabled: !enabled });
      range.addEventListener('input', () => show(+range.value));
      range.addEventListener('change', () => set(s.key, +range.value));
      show(value(s.key, s.def));
      return h('div.ess-row.col', h('div.row', h('span', text(s.label)), h('div.spacer'), shown), range);
    }
    const swatches = h('div.ess-colors');
    const current = value(s.key, s.def) & 0xffffff;
    for (const c of HIT_COLORS) {
      swatches.append(h(`button.ess-swatch${c === current ? '.on' : ''}`, {
        type: 'button', title: hex(c), disabled: !enabled, style: { background: hex(c) },
        onclick: () => { set(s.key, c); redraw(); },
      }));
    }
    return h('div.ess-row.col', h('div.row', h('span', text(s.label)), h('div.spacer'), h('span.ess-value', hex(current).toUpperCase())), swatches);
  }

  function card(m) {
    const el = h('div.ess-card');
    const redraw = () => el.replaceWith(card(m));
    const on = value(m.key, m.def);
    el.classList.toggle('off', !on);
    el.append(
      h('div.ess-head',
        h('div.inst-icon.ess-icon', presetIcon(m.icon)),
        h('div', { style: { flex: 1, minWidth: 0 } }, h('h3', m.name), h('div.ess-desc', text(m.desc))),
        toggle(on, (v) => { set(m.key, v); redraw(); })),
      ...m.settings.map((s) => settingRow(s, on, redraw)).filter(Boolean));
    return el;
  }

  call('essentials_settings', { id: inst.id }).then((saved) => {
    values = saved || {};
    clear(grid);
    for (const m of MODULES) grid.append(card(m));
  }).catch(toastError);
  return () => { if (Object.keys(pending).length) flush(); };
}

export const ESSENTIALS_AVAILABLE = (inst) => inst.supportsBundled && inst.cpvpEssentials && !!store.info?.bundledVersion;
