// Tiny stand-in for the Modrinth API, used only by the UI screenshot test.
import http from 'node:http';

const names = ['Sodium', 'Iris Shaders', 'Lithium', 'Fabric API', 'Mod Menu', 'Entity Culling', 'ImmediatelyFast', 'FerriteCore', 'Zoomify', 'Continuity', 'AppleSkin', 'Dynamic FPS'];
const descs = ['The fastest and most compatible rendering optimization mod for Minecraft.', 'A modern shader pack loader for Minecraft intended to be compatible with existing OptiFine shader packs.', 'No-compromises game logic optimization mod.', 'Lightweight and modular API providing common hooks and intercompatibility measures.', 'Adds a mod menu to view the list of mods you have installed.', 'Using async path-tracing to hide Block-/Entities that are not visible.'];
const hit = (i) => ({ project_id: 'p' + i, slug: 'p' + i, title: names[i % names.length], author: ['jellysquid3', 'coderbot', 'modmuss50', 'Prospector', 'tr7zw'][i % 5],
	description: descs[i % descs.length], downloads: 1e7 / (i + 1) + 12345, follows: 40000 / (i + 1), icon_url: null,
	display_categories: [['optimization', 'fabric'], ['decoration'], ['utility', 'library']][i % 3], project_type: 'mod' });
const project = (id) => ({ id, slug: id, title: names[+id.slice(1) % names.length], description: descs[0], project_type: 'mod', downloads: 98765432, followers: 34567,
	license: { id: 'MIT' }, loaders: ['fabric', 'quilt'], gallery: [],
	body: '# Sodium\n\nSodium is a powerful rendering engine for Minecraft which **greatly improves** frame rates and stuttering.\n\n## Features\n\n- Up to 3x higher frame rates\n- Fewer micro-stutters\n- Better graphics quality\n\nSee [the wiki](https://modrinth.com) for more.' });
const versions = (id) => [1, 2, 3].map(n => ({ id: `${id}-v${n}`, project_id: id, name: `${names[0]} 0.${8 - n}.0 for 1.21.11`, version_number: `0.${8 - n}.0`, version_type: n === 2 ? 'beta' : 'release',
	loaders: ['fabric', 'quilt'], game_versions: ['1.21.10', '1.21.11'], date_published: '2026-11-0' + n + 'T10:00:00Z', downloads: 400000 / n, files: [], dependencies: [] }));

http.createServer((req, res) => {
	const u = new URL(req.url, 'http://x');
	let body;
	if (u.pathname === '/v2/search') body = { hits: Array.from({ length: 12 }, (_, i) => hit(i + +(u.searchParams.get('offset') || 0))), total_hits: 120 };
	else if (u.pathname === '/v2/tag/category') body = ['adventure', 'decoration', 'equipment', 'library', 'magic', 'optimization', 'storage', 'technology', 'utility', 'worldgen'].map(name => ({ name, project_type: 'mod', header: 'categories' }));
	else if (/^\/v2\/project\/[^/]+\/version$/.test(u.pathname)) body = versions(u.pathname.split('/')[3]);
	else if (/^\/v2\/project\//.test(u.pathname)) body = project(u.pathname.split('/')[3]);
	else { res.writeHead(404); return res.end('{}'); }
	res.writeHead(200, { 'Content-Type': 'application/json' });
	res.end(JSON.stringify(body));
}).listen(+process.argv[2] || 8765, '127.0.0.1');
