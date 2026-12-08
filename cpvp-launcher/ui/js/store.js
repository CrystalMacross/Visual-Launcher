// Shared state of the UI and a tiny publish/subscribe.

import { call } from './api.js';

export const store = {
  info: null,
  settings: null,
  accounts: [],
  avatars: new Map(),
  instances: [],
  running: new Set(),
  launching: new Set(),
  progress: new Map(),
  logs: new Map(),
  exits: new Map(),
  startup: new Map(),
  listeners: new Set(),

  on(fn) {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  },
  emit(what, detail) {
    for (const fn of [...this.listeners]) {
      try { fn(what, detail); } catch (e) { console.error(e); }
    }
  },

  async loadAll() {
    const [info, settings, accounts, instances] = await Promise.all([
      call('app_info'), call('get_settings'), call('list_accounts'), call('list_instances'),
    ]);
    Object.assign(this, { info, settings, accounts, instances });
    for (const i of instances) if (i.running) this.running.add(i.id);
  },
  async refreshInstances() {
    this.instances = await call('list_instances');
    this.emit('instances');
  },
  async refreshAccounts() {
    this.accounts = await call('list_accounts');
    this.emit('accounts');
  },
  async saveSettings(patch) {
    this.settings = await call('save_settings', { settings: { ...this.settings, ...patch } });
    this.emit('settings');
    return this.settings;
  },

  instance(id) {
    return this.instances.find((i) => i.id === id);
  },
  selectedInstance() {
    return this.instance(this.settings?.selectedInstance) || this.instances[0] || null;
  },
  account() {
    return this.accounts.find((a) => a.selected) || this.accounts[0] || null;
  },
  async avatar(uuid) {
    if (this.avatars.has(uuid)) return this.avatars.get(uuid);
    const url = await call('account_avatar', { uuid }).catch(() => null);
    this.avatars.set(uuid, url);
    return url;
  },
  /** A Modrinth logo as data URL (fetched by the Rust side, kept for this session). */
  modrinthImage(url) {
    if (!url || !this.settings?.modrinthImages) return Promise.reject(new Error('no image'));
    if (!this.images) this.images = new Map();
    if (!this.images.has(url)) {
      const p = call('mr_image', { url }).catch(() => call('mr_image', { url }));
      p.catch(() => this.images.delete(url));
      this.images.set(url, p);
    }
    return this.images.get(url);
  },
  log(id) {
    if (!this.logs.has(id)) this.logs.set(id, []);
    return this.logs.get(id);
  },
};
