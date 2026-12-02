// UI smoke test: launches the built app with a throwaway profile and captures every main screen.
const { _electron: electron } = require('playwright');
const path = require('path');
const fs = require('fs');
const os = require('os');

(async () => {
	const out = process.argv[2] || 'test-shots';
	fs.mkdirSync(out, { recursive: true });
	const profile = fs.mkdtempSync(path.join(os.tmpdir(), '3434-ui-'));
	const app = await electron.launch({
		executablePath: path.join(__dirname, '../node_modules/electron/dist/electron'),
		args: [path.join(__dirname, '..'), '--no-sandbox', `--user-data-dir=${profile}`],
		env: { ...process.env, L3434_MODRINTH_API: 'http://127.0.0.1:8765/v2' },
	});
	const win = await app.firstWindow();
	await win.setViewportSize({ width: 1280, height: 800 });
	const shot = async (name) => { await win.waitForTimeout(700); await win.screenshot({ path: path.join(out, name + '.png') }); };
	const errors = [];
	win.on('pageerror', e => errors.push(String(e)));
	win.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });

	await win.waitForSelector('.onboard-card');
	await shot('01-onboarding');
	await win.click('text=Nutzungsbedingungen und die');
	await win.click('text=Datenschutzerklärung gelesen');
	await shot('02-onboarding-checked');
	await win.click('button:has-text("Weiter")');
	await shot('03-onboarding-login');
	await win.click('button:has-text("Später")');
	await shot('04-home');
	console.log('search ->', JSON.stringify(await win.evaluate(() => window.launcher.invoke('mr:search', { query: '', type: 'mod' })) ).slice(0, 200));
	await win.click('.nav-item:has-text("Bibliothek")');
	await win.waitForSelector('.project');
	await shot('05-library');
	await win.click('.project >> nth=0');
	await win.waitForSelector('.md h1');
	await shot('06-project');
	await win.click('.tab:has-text("Versionen")');
	await shot('07-project-versions');
	await win.keyboard.press('Escape');
	await win.click('.nav-item:has-text("Instanzen")');
	await shot('08-instances');
	await win.click('button:has-text("Neue Instanz")');
	await shot('09-create-instance');
	await win.keyboard.press('Escape');
	await win.click('.inst-card.builtin');
	await shot('10-instance-3434');
	await win.click('.nav-item:has-text("Einstellungen")');
	await shot('11-settings');
	await win.click('.settings-nav >> text=Datenschutz');
	await shot('12-privacy');
	await win.click('.settings-nav >> text=Rechtliches');
	await win.click('.setting:has-text("Datenschutzerklärung") button');
	await win.waitForSelector('.md table');
	await shot('13-legal');
	await win.keyboard.press('Escape');
	// Azure client ID entered in the launcher
	await win.click('.nav-item:has-text("Einstellungen")');
	await win.click('.settings-nav >> text=Konten');
	await shot('14-azure-setup');
	await win.fill('input[placeholder^="1a2b3c4d"]', 'keine-id');
	if (!(await win.isDisabled('button:has-text("Speichern")'))) errors.push('invalid id accepted');
	const bad = await win.evaluate(() => window.launcher.invoke('settings:setAzureClientId', 'keine-id'));
	if (bad.ok) errors.push('invalid id saved');
	const testId = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';
	await win.fill('input[placeholder^="1a2b3c4d"]', testId);
	await win.click('button:has-text("Speichern")');
	await win.waitForTimeout(500);
	const info = await win.evaluate(() => window.launcher.invoke('app:info'));
	if (!info.value.msConfigured) errors.push('client id not active after saving');
	await shot('15-azure-saved');
	// the login window must open Microsoft's page with this client ID
	const loginPromise = win.evaluate(() => window.launcher.invoke('accounts:login'));
	const popup = await app.waitForEvent('window', { timeout: 15000 }).catch(() => null);
	await win.waitForTimeout(1500);
	const urls = await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().map(w => w.webContents.getURL()));
	const authUrl = urls.find(u => u.includes('login.microsoftonline.com') || u.includes('login.live.com'));
	console.log('login window ->', authUrl ? authUrl.slice(0, 120) : urls);
	if (!authUrl || !authUrl.includes(testId)) errors.push('login window did not use the entered client id');
	await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().filter(w => w.getParentWindow()).forEach(w => w.close()));
	const res = await loginPromise;
	console.log('login closed ->', res.error);
	void popup;
	// the built-in instance must exist with the bundled client jar mapping
	const list = await win.evaluate(() => window.launcher.invoke('instances:list'));
	const builtin = list.value.find(i => i.builtin);
	if (!builtin || builtin.mc !== '1.21.11') errors.push('built-in instance missing');
	const login = await win.evaluate(() => window.launcher.invoke('instances:launch', '3434-client'));
	console.log('launch without account ->', login.error);
	await app.close();
	console.log(errors.length ? 'ERRORS:\n' + errors.join('\n') : 'no renderer errors');
	process.exit(errors.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
