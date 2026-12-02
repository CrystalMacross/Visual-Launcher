import { app } from 'electron';
import path from 'node:path';

/** Everything the launcher writes lives under the per-user app data folder. */
export const root = () => app.getPath('userData');
export const shared = () => path.join(root(), 'minecraft');        // versions, libraries, assets
export const runtimes = () => path.join(root(), 'runtimes');       // Java runtimes from Mojang
export const instancesDir = () => path.join(root(), 'instances');
export const instanceDir = (id: string) => path.join(instancesDir(), id);
export const gameDir = (id: string) => path.join(instanceDir(id), 'minecraft');
export const dataFile = (name: string) => path.join(root(), name);

/** Bundled files (3434 Client jar, legal texts). */
export const resource = (...p: string[]) =>
	app.isPackaged ? path.join(process.resourcesPath, ...p) : path.join(app.getAppPath(), 'resources', ...p);
