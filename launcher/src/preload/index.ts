import { contextBridge, ipcRenderer } from 'electron';

/** The only bridge between the UI and the system. Every call returns {ok, value | error}. */
const call = (ch: string) => (...args: unknown[]) => ipcRenderer.invoke(ch, ...args);
const on = (ch: string) => (fn: (data: any) => void) => {
	const l = (_e: unknown, d: any) => fn(d);
	ipcRenderer.on(ch, l);
	return () => { ipcRenderer.removeListener(ch, l); };
};

const channels = [
	'win:minimize', 'win:maximize', 'win:close', 'app:info', 'app:openExternal', 'app:legal',
	'consent:get', 'consent:accept', 'consent:revoke', 'settings:get', 'settings:set', 'settings:setAzureClientId',
	'accounts:list', 'accounts:login', 'accounts:select', 'accounts:remove',
	'versions:list', 'versions:loaders',
	'instances:list', 'instances:create', 'instances:update', 'instances:remove', 'instances:content', 'instances:toggle',
	'instances:removeContent', 'instances:openFolder', 'instances:stop', 'instances:launch',
	'mr:search', 'mr:project', 'mr:versions', 'mr:categories', 'mr:install', 'mr:installModpack',
	'privacy:overview', 'privacy:export', 'privacy:erase',
];

contextBridge.exposeInMainWorld('launcher', {
	invoke: (ch: string, ...args: unknown[]) => channels.includes(ch) ? ipcRenderer.invoke(ch, ...args) : Promise.reject(new Error('blocked')),
	onTask: on('task'),
	onLog: on('log'),
	onInstance: on('instance'),
	onWindow: on('window'),
});
void call;
