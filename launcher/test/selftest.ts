// End-to-end check of the game pipeline, run inside Electron with a throwaway data folder:
// downloads Java + Minecraft + Fabric from the official servers, sets up the 3434 Client
// instance and starts the game with an offline test profile until the client reports it loaded.
import { app } from 'electron';
import fs from 'node:fs';
import path from 'node:path';
import * as game from '../src/main/game';
import * as instances from '../src/main/instances';
import { gameDir } from '../src/main/paths';

const dataDir = process.env.SELFTEST_DIR!;
app.setPath('userData', dataDir);

app.whenReady().then(async () => {
	const started = Date.now();
	try {
		instances.ensureBuiltin();
		instances.syncClientJar();
		// Modrinth is not reachable in CI sandboxes: drop in Fabric API from a local file
		fs.copyFileSync(process.env.SELFTEST_FABRIC_API!, path.join(gameDir(instances.BUILTIN_ID), 'mods', 'fabric-api.jar'));
		const inst = instances.get(instances.BUILTIN_ID);
		const lv = await game.latestLoader('fabric', inst.mc);
		let last = '';
		const installed = await game.install(inst.mc, 'fabric', lv, (label, d, t) => {
			const line = `${label} ${t > 1 ? Math.floor(d / t * 100) + '%' : ''}`;
			if (line !== last && (d === t || d % 500 === 0)) console.log('[install]', line);
			last = line;
		});
		console.log('[install] done in', Math.round((Date.now() - started) / 1000), 's; java =', installed.java);
		let ok = false;
		const proc = game.launch(installed, {
			gameDir: gameDir(instances.BUILTIN_ID), account: { id: '00000000000000000000000000003434', name: 'Tester3434', mcToken: 'offline' },
			memoryMb: 2048, extraJvm: '', width: 854, height: 480, fullscreen: false,
			onLog: l => {
				if (/Loading \d+ mods|3434 Client loaded|Backend library|blocks.png-atlas/.test(l)) console.log("[game]", l.slice(0, 160));
				if (/3434 Client loaded with/.test(l)) ok = true;
				if (/Created: .*minecraft:textures\/atlas\/blocks/.test(l) && ok) { console.log('SELFTEST OK'); proc.kill(); }
			},
			onExit: code => { console.log('[game] exit', code); app.exit(ok ? 0 : 1); },
		});
		setTimeout(() => { console.log('timeout'); proc.kill(); }, 240_000);
	} catch (e) {
		console.error('SELFTEST FAILED', e);
		app.exit(1);
	}
});
