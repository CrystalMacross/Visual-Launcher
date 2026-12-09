// Design preview without the Rust side: answers commands with sample data. Never used inside the app.

const listeners = new Map();
const essentials = { damageTint: true, hitColor: 0x22d3ee, hitStrength: 55, motionBlur: false };
const boost = { entityCulling: true, particleCulling: true, fastChunkRendering: true };
export function on(event, handler) {
  if (!listeners.has(event)) listeners.set(event, new Set());
  listeners.get(event).add(handler);
  return () => listeners.get(event).delete(handler);
}
function emit(event, payload) {
  for (const handler of listeners.get(event) || []) handler(payload);
}
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const now = () => Math.floor(Date.now() / 1000);
const params = new URLSearchParams(location.search);

function square(colors, size = 64) {
  const c = document.createElement('canvas');
  c.width = c.height = size;
  const g = c.getContext('2d');
  const grad = g.createLinearGradient(0, 0, size, size);
  grad.addColorStop(0, colors[0]);
  grad.addColorStop(1, colors[1]);
  g.fillStyle = grad;
  g.fillRect(0, 0, size, size);
  g.fillStyle = 'rgba(255,255,255,.85)';
  g.font = `bold ${size * 0.42}px sans-serif`;
  g.textAlign = 'center';
  g.textBaseline = 'middle';
  g.fillText(colors[2] || '', size / 2, size / 2 + 2);
  return c.toDataURL();
}

function face() {
  const c = document.createElement('canvas');
  c.width = c.height = 8;
  const g = c.getContext('2d');
  const px = ['#3b2414', '#3b2414', '#3b2414', '#3b2414', '#3b2414', '#3b2414', '#3b2414', '#3b2414',
    '#3b2414', '#3b2414', '#4a2f1a', '#4a2f1a', '#4a2f1a', '#4a2f1a', '#3b2414', '#3b2414',
    '#3b2414', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#3b2414',
    '#c9906a', '#ffffff', '#5b3bd6', '#c9906a', '#c9906a', '#5b3bd6', '#ffffff', '#c9906a',
    '#c9906a', '#c9906a', '#c9906a', '#a86d4f', '#a86d4f', '#c9906a', '#c9906a', '#c9906a',
    '#c9906a', '#c9906a', '#8a4f3a', '#c9906a', '#c9906a', '#8a4f3a', '#c9906a', '#c9906a',
    '#c9906a', '#c9906a', '#8a4f3a', '#8a4f3a', '#8a4f3a', '#8a4f3a', '#c9906a', '#c9906a',
    '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a', '#c9906a'];
  px.forEach((color, i) => { g.fillStyle = color; g.fillRect(i % 8, Math.floor(i / 8), 1, 1); });
  return c.toDataURL();
}

const settings = {
  language: params.get('lang') || 'de', memoryMb: 4096, gc: 'g1', javaPath: null, jvmArgs: '', concurrentDownloads: 32, effects: params.get('effects') || 'full',
  afterLaunch: 'keep', fastStart: true, logRetentionDays: 14, msaClientId: '', selectedInstance: 'cpvp-7f3a', selectedAccount: 'a1',
  privacyNoticeSeen: !params.has('notice'), modrinthImages: true, highPerformanceGpu: true, gamePriority: true,
};
let accounts = params.has('anon') ? [] : [{ uuid: 'a1', name: 'CrystalKing', skinUrl: 'x', selected: true, signedIn: true }];
const base = { fpsBoost: true, supportsBoost: true, boostActive: true, loaderVersion: '0.20.1', memoryMb: null, jvmArgs: null, gc: null, width: null, height: null, joinServer: null, iconData: null, running: false };
let instances = [
  { ...base, id: 'cpvp-7f3a', name: 'CPVP', gameVersion: '1.21.11', loader: 'fabric', icon: 'crystal', created: now() - 900000, lastPlayed: now() - 7200, playTimeSecs: 44280, cpvpEssentials: true, supportsBundled: true, bundledActive: true, prepared: true },
  { ...base, id: 'anchor-2b1c', name: 'Anchor Training', gameVersion: '1.21.11', loader: 'fabric', icon: 'anchor', created: now() - 500000, lastPlayed: now() - 260000, playTimeSecs: 8100, cpvpEssentials: true, supportsBundled: true, bundledActive: true, prepared: true, joinServer: 'pvp.example.net' },
  { ...base, id: 'sword-9d0e', name: 'Sword PvP', gameVersion: '1.21.11', loader: 'fabric', icon: 'sword', created: now() - 300000, lastPlayed: null, playTimeSecs: 0, cpvpEssentials: true, supportsBundled: true, bundledActive: true, prepared: false },
  { ...base, id: 'vanilla-4c2d', name: 'Vanilla Survival', gameVersion: '1.21.4', loader: 'vanilla', loaderVersion: null, icon: 'pearl', created: now() - 200000, lastPlayed: now() - 1200000, playTimeSecs: 196000, cpvpEssentials: false, supportsBundled: false, bundledActive: false, prepared: true },
];

const mods = () => [
  { file: 'cpvp-essentials-1.2.0.jar', kind: 'mod', enabled: true, name: 'CPVP Essentials', version: '1.2.0', description: 'Crystal PvP essentials', authors: ['CrystalMacross'], modId: 'cpvpessentials', icon: square(['#ff6ef0', '#7b2cff', '◆']), size: 210000, isDir: false, source: 'bundled' },
  { file: 'fabric-api-0.141.7+1.21.11.jar', kind: 'mod', enabled: true, name: 'Fabric API', version: '0.141.7+1.21.11', description: 'Core API module providing key hooks and intercompatibility features.', authors: ['FabricMC'], icon: square(['#dbd0b4', '#8a7b5c', 'F']), size: 2400000, isDir: false, source: 'modrinth', projectId: 'P7dR8mSH' },
  { file: 'cpvp-boost-1.0.0.jar', kind: 'mod', enabled: true, name: 'CPVP Boost', version: '1.0.0', description: 'Client performance mod from the CPVP Launcher.', authors: ['CrystalMacross'], modId: 'cpvpboost', icon: square(['#36d6ff', '#7b2cff', '⚡']), size: 30000, isDir: false, source: 'bundled' },
  { file: 'modmenu-17.0.0.jar', kind: 'mod', enabled: true, name: 'Mod Menu', version: '17.0.0', description: 'Adds a mod menu to view the list of mods you have installed.', authors: ['Prospector'], icon: square(['#7aa7ff', '#3651c9', 'M']), size: 690000, isDir: false, source: 'modrinth' },
  { file: 'hitbox-colors-1.3.jar.disabled', kind: 'mod', enabled: false, name: 'Hitbox Colors', version: '1.3', description: 'Eigene Mod, nicht auf Modrinth – per Upload hinzugefügt.', authors: [], icon: null, size: 41000, isDir: false, source: 'upload' },
];
const packs = () => [
  { file: 'Crystal-PvP-16x.zip', kind: 'resourcePack', enabled: true, name: 'Crystal-PvP-16x', description: 'Klare Kristalle, kurze Schwerter · 1.21', icon: square(['#c08bff', '#36d6ff', '16']), size: 3800000, isDir: false, source: 'upload' },
  { file: 'Low-Fire.zip', kind: 'resourcePack', enabled: true, name: 'Low Fire', description: 'Niedrigeres Feuer', icon: square(['#ffb15c', '#ff4f6d', '🔥']), size: 120000, isDir: false, source: 'modrinth' },
];

const hits = [
  ['AANobbMI', 'Sodium', 'jellysquid3_', 'The fastest and most compatible rendering optimization mod for Minecraft. Now available for both NeoForge and Fabric!', 98500000, 31000, ['#5ee8a0', '#139b6d', 'S']],
  ['gvQqBUqZ', 'Lithium', 'jellysquid3_', 'No-compromises game logic optimization mod. Well suited for clients and servers of all kinds.', 61200000, 15400, ['#a3f7d2', '#27a37a', 'L']],
  ['P7dR8mSH', 'Fabric API', 'modmuss50', 'Lightweight and modular API providing common hooks and intercompatibility measures utilized by mods using the Fabric toolchain.', 140100000, 23800, ['#dbd0b4', '#8a7b5c', 'F']],
  ['mOgUt4GM', 'Mod Menu', 'Prospector', 'Adds a mod menu to view the list of mods you have installed.', 79800000, 18900, ['#7aa7ff', '#3651c9', 'M']],
  ['YL57xq9U', 'Iris Shaders', 'coderbot', 'A modern shader pack loader for Minecraft intended to be compatible with existing OptiFine shader packs.', 72400000, 21700, ['#d58bff', '#6b2cff', 'I']],
  ['NNAgCjsB', 'Entity Culling', 'tr7zw', 'Using async path-tracing to hide Block-/Entities that are not visible.', 38100000, 9800, ['#ffd36e', '#ff8a3d', 'E']],
  ['5ZwdcRci', 'ImmediatelyFast', 'RaphiMC', 'Speed up immediate mode rendering in Minecraft.', 30900000, 7300, ['#ff8fd1', '#c2337f', 'IF']],
  ['w7ThoJFB', 'Zoomify', 'isXander', 'A zoom mod with infinite customizability.', 16400000, 5400, ['#7ce7ff', '#2b7bd6', 'Z']],
  ['uXXizFIs', 'FerriteCore', 'malte0811', 'Memory usage optimizations.', 52700000, 8100, ['#c9c9d6', '#6c6c7f', 'Fe']],
];

export async function call(cmd, args) {
  await wait(cmd.startsWith('mr_') ? 380 : 60);
  switch (cmd) {
    case 'app_info': return { version: '1.0.0', os: 'windows', arch: 'x86_64', bundledVersion: '1.2.0', boostVersion: '1.0.0', bundledGameVersion: '1.21.11', bundledGameVersions: ['26.4', '1.21.11'], keychainPersistent: true, clientIdConfigured: true, clientIdBuiltin: true, dataDir: 'C:\\Users\\Spieler\\AppData\\Roaming\\CPVP Launcher', totalMemoryMb: 16384, defaultMemoryMb: 4096, javaSupported: true };
    case 'get_settings': return { ...settings };
    case 'save_settings': Object.assign(settings, args.settings); return { ...settings };
    case 'list_accounts': return accounts.map((a) => ({ ...a }));
    case 'account_avatar': return face();
    case 'select_account': accounts = accounts.map((a) => ({ ...a, selected: a.uuid === args.uuid })); return null;
    case 'logout': accounts = accounts.filter((a) => a.uuid !== args.uuid); return null;
    case 'login': {
      for (const step of ['browser', 'microsoft', 'xbox', 'minecraft', 'profile']) { emit('auth-step', step); await wait(700); }
      accounts = [{ uuid: 'a1', name: 'CrystalKing', skinUrl: 'x', selected: true, signedIn: true }];
      return accounts[0];
    }
    case 'cancel_login': return null;
    case 'list_instances': return instances.map((i) => ({ ...i }));
    case 'game_versions': return ['1.21.11', '1.21.10', '1.21.9', '1.21.8', '1.21.4', '1.21.1', '1.20.6', '1.20.1', '1.19.4', '1.18.2', '1.16.5', '1.12.2', '1.8.9'].map((id) => ({ id, kind: 'release', releaseTime: '', fabric: !['1.12.2', '1.8.9'].includes(id) }));
    case 'create_instance': {
      const inst = { ...base, id: `new-${Math.random().toString(16).slice(2, 6)}`, name: args.new.name, gameVersion: args.new.gameVersion, loader: args.new.loader, icon: args.new.icon, created: now(), lastPlayed: null, playTimeSecs: 0, cpvpEssentials: true, supportsBundled: args.new.gameVersion === '1.21.11', bundledActive: args.new.gameVersion === '1.21.11' && args.new.loader === 'fabric', prepared: false };
      instances.unshift(inst);
      return inst;
    }
    case 'update_instance': instances = instances.map((i) => (i.id === args.instance.id ? { ...i, ...args.instance } : i)); return instances.find((i) => i.id === args.instance.id);
    case 'set_instance_preset': instances = instances.map((i) => (i.id === args.id ? { ...i, icon: args.preset, iconData: null } : i)); return instances.find((i) => i.id === args.id);
    case 'list_content': return args.kind === 'mod' ? mods() : args.kind === 'resourcePack' ? packs() : [];
    case 'pick_content': return [];
    case 'mr_installed': return ['P7dR8mSH'];
    case 'mr_identify': return 0;
    case 'apply_fps_options': return 9;
    case 'essentials_settings': return { ...essentials };
    case 'save_essentials_settings': Object.assign(essentials, args.changes); return { ...essentials };
    case 'boost_settings': return { ...boost };
    case 'save_boost_settings': Object.assign(boost, args.changes); return { ...boost };
    case 'mr_search': {
      const type = args.query.projectType;
      const list = type === 'mod' ? hits : type === 'shader' ? [hits[4]] : [hits[0], hits[5]];
      const filtered = list.filter((x) => !args.query.query || x[1].toLowerCase().includes(args.query.query.toLowerCase()));
      return { hits: filtered.map(([id, title, author, description, downloads, follows, colors]) => ({ project_id: id, slug: title.toLowerCase(), title, author, description, downloads, follows, icon_url: `mock:${colors.join('|')}`, categories: ['optimization'], display_categories: ['optimization', 'fabric'], project_type: type })), offset: 0, limit: 24, total_hits: filtered.length };
    }
    case 'mr_image': return args.url.startsWith('mock:') ? square(args.url.slice(5).split('|')) : null;
    case 'mr_project': return { id: args.id, slug: 'sodium', title: 'Sodium', project_type: 'mod', body: '# Sodium\n\nSodium is a **powerful rendering engine** for Minecraft which greatly improves frame rates and micro-stutter.\n\n![screenshot](https://cdn.modrinth.com/x.png)\n\n## Features\n- Modern OpenGL rendering\n- Fewer stutters\n- Works with `Iris`\n\nMore on [GitHub](https://github.com/CaffeineMC/sodium).', gallery: [], source_url: 'https://github.com/CaffeineMC/sodium' };
    case 'mr_versions': return [
      { id: 'v1', project_id: args.id, name: 'Sodium 0.8.2', version_number: 'mc1.21.11-0.8.2-fabric', version_type: 'release', game_versions: ['1.21.11'], loaders: ['fabric'], files: [], dependencies: [] },
      { id: 'v2', project_id: args.id, name: 'Sodium 0.8.1', version_number: 'mc1.21.11-0.8.1-fabric', version_type: 'release', game_versions: ['1.21.11'], loaders: ['fabric'], files: [], dependencies: [] },
      { id: 'v3', project_id: args.id, name: 'Sodium 0.8.0 beta 3', version_number: 'mc1.21.11-0.8.0-beta.3', version_type: 'beta', game_versions: ['1.21.11'], loaders: ['fabric'], files: [], dependencies: [] }];
    case 'mr_install': await wait(900); return [{ projectId: args.projectId, title: 'Mod', file: 'mod.jar', kind: 'mod', dependency: false }];
    case 'privacy_overview': return { dataDir: '', accounts: accounts.length, keychainPersistent: true, instances: instances.length, logsBytes: 184000, cacheBytes: 2300000, gameFilesBytes: 690000000, instancesBytes: 410000000 };
    case 'game_log': return [];
    case 'launch': {
      const id = args.id;
      for (const [stage, total] of [['metadata', 0], ['libraries', 70], ['assets', 4200]]) {
        for (let i = 0; i <= 5; i++) { emit('progress', { task: id, stage, done: Math.round((total * i) / 5), total, bytes: i * 20e6, bytesTotal: total ? 100e6 : 0 }); await wait(220); }
      }
      emit('progress', { task: id, stage: 'running', done: 0, total: 0, bytes: 0, bytesTotal: 0 });
      emit('game-state', { id, running: true, exit: null });
      emit('game-log', { id, lines: [{ line: '[21:04:06] [main/INFO]: Loading Minecraft 1.21.11 with Fabric Loader 0.20.1', error: false }, { line: '[21:04:12] [Render thread/INFO]: CPVP Essentials 1.2.0 loaded - press Right Shift in game or type /cpvp', error: false }, { line: '[21:04:13] [Render thread/WARN]: Missing sound for event: minecraft:item.goat_horn.play', error: false }] });
      return { startupMs: 7, fastPath: true };
    }
    case 'kill_game': emit('game-state', { id: args.id, running: false, exit: { code: 0, seconds: 30, crashReport: null, killed: true } }); return null;
    default: return null;
  }
}
