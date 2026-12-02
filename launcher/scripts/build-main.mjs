import { build } from 'esbuild';

const common = { bundle: true, platform: 'node', target: 'node22', format: 'cjs', sourcemap: false, external: ['electron'], logLevel: 'info' };
await build({ ...common, entryPoints: ['src/main/index.ts'], outfile: 'out/main/index.js' });
await build({ ...common, entryPoints: ['src/preload/index.ts'], outfile: 'out/preload/index.js' });
