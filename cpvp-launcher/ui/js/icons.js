// Inline SVG icons (stroke style) and the built-in instance pictures. Trusted, static markup only.

const s = (body, extra = '') =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" ${extra}>${body}</svg>`;

export const ICONS = {
  home: s('<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9.5"/>'),
  layers: s('<path d="m12 3 9 5-9 5-9-5 9-5Z"/><path d="m3 13 9 5 9-5"/><path d="m3 17.5 9 5 9-5" opacity=".5"/>'),
  library: s('<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><path d="M17.5 14v7M14 17.5h7"/>'),
  settings: s('<path d="M12.2 2h-.4a2 2 0 0 0-2 2v.2a2 2 0 0 1-1 1.7l-.4.3a2 2 0 0 1-2 0l-.2-.1a2 2 0 0 0-2.7.7l-.2.4a2 2 0 0 0 .7 2.7l.2.1a2 2 0 0 1 1 1.7v.5a2 2 0 0 1-1 1.7l-.2.2a2 2 0 0 0-.7 2.7l.2.4a2 2 0 0 0 2.7.7l.2-.1a2 2 0 0 1 2 0l.4.3a2 2 0 0 1 1 1.7v.2a2 2 0 0 0 2 2h.4a2 2 0 0 0 2-2v-.2a2 2 0 0 1 1-1.7l.4-.3a2 2 0 0 1 2 0l.2.1a2 2 0 0 0 2.7-.7l.2-.4a2 2 0 0 0-.7-2.7l-.2-.1a2 2 0 0 1-1-1.7v-.5a2 2 0 0 1 1-1.7l.2-.1a2 2 0 0 0 .7-2.7l-.2-.4a2 2 0 0 0-2.7-.7l-.2.1a2 2 0 0 1-2 0l-.4-.3a2 2 0 0 1-1-1.7V4a2 2 0 0 0-2-2Z"/><circle cx="12" cy="12" r="3"/>'),
  shield: s('<path d="M12 22s8-3.5 8-10V5l-8-3-8 3v7c0 6.5 8 10 8 10Z"/><path d="m9 12 2 2 4-4"/>'),
  play: s('<path d="M7 4.5v15a1 1 0 0 0 1.5.86l12.4-7.5a1 1 0 0 0 0-1.72L8.5 3.64A1 1 0 0 0 7 4.5Z" fill="currentColor" stroke="none"/>'),
  stop: s('<rect x="6" y="6" width="12" height="12" rx="2.5" fill="currentColor" stroke="none"/>'),
  plus: s('<path d="M12 5v14M5 12h14"/>'),
  folder: s('<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/>'),
  upload: s('<path d="M12 15V4"/><path d="m7 9 5-5 5 5"/><path d="M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/>'),
  download: s('<path d="M12 4v11"/><path d="m7 10 5 5 5-5"/><path d="M4 19h16"/>'),
  trash: s('<path d="M4 7h16"/><path d="M9 7V4.5A1.5 1.5 0 0 1 10.5 3h3A1.5 1.5 0 0 1 15 4.5V7"/><path d="M6 7l1 12.5A1.5 1.5 0 0 0 8.5 21h7a1.5 1.5 0 0 0 1.5-1.5L18 7"/>'),
  more: s('<circle cx="5" cy="12" r="1.3" fill="currentColor"/><circle cx="12" cy="12" r="1.3" fill="currentColor"/><circle cx="19" cy="12" r="1.3" fill="currentColor"/>'),
  copy: s('<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>'),
  search: s('<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>'),
  close: s('<path d="M6 6l12 12M18 6 6 18"/>'),
  check: s('<path d="m5 12.5 4.5 4.5L19 7.5"/>'),
  chevronDown: s('<path d="m6 9 6 6 6-6"/>'),
  chevronUp: s('<path d="m6 15 6-6 6 6"/>'),
  chevronLeft: s('<path d="m15 18-6-6 6-6"/>'),
  chevronRight: s('<path d="m9 18 6-6-6-6"/>'),
  clock: s('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>'),
  calendar: s('<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>'),
  heart: s('<path d="M12 20s-7.5-4.6-7.5-10A4.5 4.5 0 0 1 12 7.5 4.5 4.5 0 0 1 19.5 10c0 5.4-7.5 10-7.5 10Z"/>'),
  user: s('<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>'),
  logout: s('<path d="M15 4h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-3"/><path d="M10 17l-5-5 5-5"/><path d="M5 12h11"/>'),
  swap: s('<path d="M7 7h13l-4-4"/><path d="M17 17H4l4 4"/>'),
  image: s('<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="9" cy="9" r="2"/><path d="m21 15-5-5L5 21"/>'),
  camera: s('<path d="M4 8a2 2 0 0 1 2-2h1.5l1.5-2h6l1.5 2H18a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8Z"/><circle cx="12" cy="12.5" r="3.5"/>'),
  sparkles: s('<path d="M12 3l1.6 4.4L18 9l-4.4 1.6L12 15l-1.6-4.4L6 9l4.4-1.6L12 3Z"/><path d="M19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8L19 15Z"/>'),
  cube: s('<path d="m12 2 9 5v10l-9 5-9-5V7l9-5Z"/><path d="m3 7 9 5 9-5M12 12v10"/>'),
  package: s('<path d="m16.5 9.4-9-5.2"/><path d="M21 16V8a2 2 0 0 0-1-1.7l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.7l7 4a2 2 0 0 0 2 0l7-4a2 2 0 0 0 1-1.7Z"/><path d="M3.3 7 12 12l8.7-5M12 22V12"/>'),
  palette: s('<path d="M12 21a9 9 0 1 1 9-9c0 2.5-2 3.5-4 3.5h-1.5a1.5 1.5 0 0 0-1 2.6A1.7 1.7 0 0 1 12 21Z"/><circle cx="7.5" cy="10.5" r="1" fill="currentColor"/><circle cx="12" cy="7.5" r="1" fill="currentColor"/><circle cx="16.5" cy="10.5" r="1" fill="currentColor"/>'),
  sun: s('<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>'),
  terminal: s('<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="m7 9 3 3-3 3M13 15h4"/>'),
  sliders: s('<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>'),
  cpu: s('<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/>'),
  zap: s('<path d="M13 2 4 14h7l-1 8 9-12h-7l1-8Z"/>'),
  globe: s('<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>'),
  lock: s('<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>'),
  key: s('<circle cx="7.5" cy="15.5" r="4.5"/><path d="m10.7 12.3 9.3-9.3M17 6l3 3M14 9l2 2"/>'),
  eyeOff: s('<path d="M3 3l18 18"/><path d="M10.6 5.1A10.8 10.8 0 0 1 12 5c6 0 10 7 10 7a17 17 0 0 1-3.2 4.1M6.6 6.6A17 17 0 0 0 2 12s4 7 10 7a9.7 9.7 0 0 0 5.4-1.6"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2"/>'),
  fileText: s('<path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9l-6-6Z"/><path d="M14 3v6h6M8 13h8M8 17h5"/>'),
  info: s('<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.5v.5"/>'),
  alert: s('<path d="M10.3 3.9 2.4 17.5A2 2 0 0 0 4.1 20.5h15.8a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4M12 16.5v.5"/>'),
  external: s('<path d="M14 4h6v6"/><path d="M20 4 10 14"/><path d="M19 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4"/>'),
  refresh: s('<path d="M21 12a9 9 0 0 1-15.3 6.4L3 16"/><path d="M3 12a9 9 0 0 1 15.3-6.4L21 8"/><path d="M21 3v5h-5M3 21v-5h5"/>'),
  wrench: s('<path d="M14.7 6.3a4 4 0 0 0 5 5l-9.4 9.4a2.1 2.1 0 0 1-3-3l9.4-9.4a4 4 0 0 0-2-2Z"/><path d="M14.7 6.3 18 3l3 3-3.3 3.3"/>'),
  memory: s('<rect x="3" y="7" width="18" height="10" rx="1.5"/><path d="M7 7v10M11 7v10M15 7v10M3 20h18"/>'),
  server: s('<rect x="3" y="4" width="18" height="7" rx="1.5"/><rect x="3" y="13" width="18" height="7" rx="1.5"/><path d="M7 7.5h.01M7 16.5h.01"/>'),
  dot: s('<circle cx="12" cy="12" r="4" fill="currentColor" stroke="none"/>'),
};

const g = (id, a, b) => `<defs><linearGradient id="${id}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs>`;

/** Built-in instance pictures (the user can also upload their own). */
export const PRESETS = {
  crystal: `<svg viewBox="0 0 64 64">${g('pc', '#ff7df2', '#9b3cff')}
    <g transform="translate(32 32) rotate(45)"><rect x="-17" y="-17" width="34" height="34" rx="4" fill="none" stroke="#f3e6ff" stroke-width="2.2" opacity=".85"/></g>
    <g transform="translate(32 32) rotate(20)"><rect x="-12.5" y="-12.5" width="25" height="25" rx="3" fill="none" stroke="#e2c6ff" stroke-width="2" opacity=".8"/></g>
    <rect x="23" y="23" width="18" height="18" rx="3.5" fill="url(#pc)"/><rect x="26" y="26" width="5" height="5" fill="#fff" opacity=".45"/><rect x="33" y="33" width="5" height="5" fill="#fff" opacity=".2"/></svg>`,
  anchor: `<svg viewBox="0 0 64 64">${g('pa', '#ffb15c', '#ff4f6d')}
    <rect x="12" y="20" width="40" height="32" rx="5" fill="#2a1d3c" stroke="#6b4f8f" stroke-width="2"/>
    <rect x="17" y="12" width="30" height="10" rx="3" fill="#3b2a55"/><rect x="20" y="27" width="24" height="18" rx="3" fill="url(#pa)"/>
    <path d="M24 36h16M32 29v14" stroke="#fff3" stroke-width="3"/><circle cx="32" cy="36" r="4" fill="#fff" opacity=".85"/></svg>`,
  sword: `<svg viewBox="0 0 64 64">${g('ps', '#7cf3ff', '#5a7bff')}
    <path d="M46 8h10v10L28 46l-10-10L46 8Z" fill="url(#ps)"/><path d="M50 12 24 38" stroke="#fff" stroke-width="2.5" opacity=".6"/>
    <path d="M14 34l16 16-4 4-5-5-6 6-4-4 6-6-5-5 2-6Z" fill="#c9b6ff"/><rect x="8" y="50" width="7" height="7" rx="1.5" transform="rotate(45 11.5 53.5)" fill="#8b6cff"/></svg>`,
  totem: `<svg viewBox="0 0 64 64">${g('pt', '#ffe680', '#ffae2e')}
    <rect x="20" y="8" width="24" height="22" rx="4" fill="url(#pt)"/><rect x="24" y="15" width="5" height="5" fill="#1d7a5a"/><rect x="35" y="15" width="5" height="5" fill="#1d7a5a"/>
    <rect x="16" y="32" width="32" height="10" rx="3" fill="#ffd257"/><rect x="22" y="42" width="20" height="14" rx="3" fill="#f2b23a"/><rect x="29" y="34" width="6" height="6" fill="#2dbb7f"/></svg>`,
  pearl: `<svg viewBox="0 0 64 64"><defs><radialGradient id="pp" cx=".35" cy=".35" r=".8"><stop offset="0" stop-color="#b9fff0"/><stop offset=".45" stop-color="#25c9a8"/><stop offset="1" stop-color="#0d3f4f"/></radialGradient></defs>
    <circle cx="32" cy="32" r="20" fill="url(#pp)"/><circle cx="32" cy="32" r="9" fill="#0a2a33" opacity=".8"/><circle cx="25" cy="24" r="4" fill="#fff" opacity=".6"/></svg>`,
  obsidian: `<svg viewBox="0 0 64 64">${g('po', '#4b2a7a', '#130b24')}
    <rect x="12" y="12" width="40" height="40" rx="6" fill="url(#po)" stroke="#8c5cd6" stroke-width="2"/>
    <path d="M18 22h10v6H18zM34 18h8v8h-8zM24 36h12v8H24zM40 34h6v12h-6z" fill="#b07bff" opacity=".45"/></svg>`,
  shield: `<svg viewBox="0 0 64 64">${g('ph', '#7cf3ff', '#7a5cff')}
    <path d="M32 6 52 13v15c0 14-9 23-20 30C21 51 12 42 12 28V13L32 6Z" fill="url(#ph)"/><path d="M32 12v40M17 26h30" stroke="#fff" stroke-width="3" opacity=".35"/></svg>`,
  flame: `<svg viewBox="0 0 64 64">${g('pf', '#ffd36e', '#ff4f6d')}
    <path d="M32 6c4 9 14 14 14 28a14 14 0 0 1-28 0c0-7 4-11 6-14 1 5 3 7 5 8 0-9 1-15 3-22Z" fill="url(#pf)"/><path d="M32 30c3 5 7 7 7 13a7 7 0 0 1-14 0c0-4 3-7 7-13Z" fill="#fff3c4"/></svg>`,
};

export const PRESET_NAMES = Object.keys(PRESETS);

/** A fresh element for an icon (the markup above is static and trusted). */
export function icon(name) {
  const tpl = document.createElement('template');
  tpl.innerHTML = (ICONS[name] || ICONS.dot).trim();
  return tpl.content.firstElementChild;
}

let uid = 0;
export function presetIcon(name) {
  // gradient ids must be unique in the document: hidden duplicates would break the pictures
  const n = ++uid;
  const markup = (PRESETS[name] || PRESETS.crystal).trim()
    .replace(/id="(\w+)"/g, (_, id) => `id="${id}-${n}"`)
    .replace(/url\(#(\w+)\)/g, (_, id) => `url(#${id}-${n})`);
  const tpl = document.createElement('template');
  tpl.innerHTML = markup;
  return tpl.content.firstElementChild;
}
