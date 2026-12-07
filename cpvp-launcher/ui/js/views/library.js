import { call } from '../api.js';
import { t, errorText } from '../i18n.js';
import { store } from '../store.js';
import { h, ic, clear, toast, toastError, segmented, select, count, letter, debounce } from '../ui.js';
import { renderMarkdown, versionLabel } from '../components.js';

const CATEGORIES = {
  mod: ['optimization', 'utility', 'game-mechanics', 'social', 'equipment', 'decoration', 'library'],
  resourcepack: ['combat', 'simplistic', 'vanilla-like', 'themed', 'tweaks', 'utility', '16x', '32x'],
  shader: ['potato', 'low', 'medium', 'high', 'vanilla-like', 'semi-realistic', 'realistic', 'fantasy'],
};
const KIND_OF = { mod: 'mod', resourcepack: 'resourcePack', shader: 'shaderPack' };

const state = { type: 'mod', query: '', sort: 'relevance', category: '', instanceId: null };

function picture(url, cls = 'mr-icon', fallback = '?') {
  const box = h(`div.${cls}`, fallback);
  if (url && store.settings.modrinthImages) {
    call('mr_image', { url }).then((src) => { clear(box).append(h('img', { src, alt: '' })); }).catch(() => {});
  }
  return box;
}

export function render(root, params) {
  if (params[0] && CATEGORIES[params[0]]) state.type = params[0];
  if (params[1]) state.instanceId = params[1];
  if (!store.instance(state.instanceId)) state.instanceId = store.selectedInstance()?.id || null;

  let offset = 0;
  let total = 0;
  let installed = new Set();
  let busy = new Set();
  let token = 0;

  const results = h('div.results');
  const moreBtn = h('button.btn', { style: { margin: '20px auto 0', display: 'flex' }, onclick: () => search(true) }, ic('chevronDown'), t('lib.more'));
  const searchInput = h('input.input', { placeholder: t('lib.search'), value: state.query });
  const cats = h('div.cat-row');
  const notice = h('div');

  const target = () => store.instance(state.instanceId);

  const instanceSelect = select(
    store.instances.map((i) => ({ value: i.id, label: `${i.name} (${versionLabel(i)})` })),
    state.instanceId,
    (v) => { state.instanceId = v; refreshInstalled().then(() => search()); },
  );
  instanceSelect.style.width = '280px';

  const typeSwitch = segmented([
    { value: 'mod', label: t('lib.mods'), icon: 'package' },
    { value: 'resourcepack', label: t('lib.packs'), icon: 'palette' },
    { value: 'shader', label: t('lib.shaders'), icon: 'sun' },
  ], state.type, (v) => { state.type = v; state.category = ''; drawCats(); search(); });

  const sortSelect = select(['relevance', 'downloads', 'follows', 'newest', 'updated'].map((s) => ({ value: s, label: t(`lib.sort.${s}`) })), state.sort, (v) => { state.sort = v; search(); });
  sortSelect.style.width = '170px';

  function drawCats() {
    clear(cats);
    cats.append(h(`button.chip${!state.category ? '.on' : ''}`, { onclick: () => { state.category = ''; drawCats(); search(); } }, '✦'));
    for (const c of CATEGORIES[state.type]) {
      cats.append(h(`button.chip${state.category === c ? '.on' : ''}`, { onclick: () => { state.category = state.category === c ? '' : c; drawCats(); search(); } }, c));
    }
  }

  async function refreshInstalled() {
    const inst = target();
    installed = new Set(inst ? await call('mr_installed', { instanceId: inst.id }).catch(() => []) : []);
  }

  function installButton(hit, { big = false, versionId = null } = {}) {
    const inst = target();
    const done = installed.has(hit.project_id) && !versionId;
    const btn = h(`button.btn${done ? '' : '.primary'}${big ? '' : '.sm'}`, { disabled: !inst || busy.has(hit.project_id) },
      done ? ic('check') : ic('download'), done ? t('lib.installed') : busy.has(hit.project_id) ? t('lib.installing') : t('lib.install'));
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!inst) return;
      busy.add(hit.project_id);
      btn.disabled = true;
      clear(btn).append(h('div.spinner', { style: { width: '14px', height: '14px', borderWidth: '2px' } }), t('lib.installing'));
      try {
        const list = await call('mr_install', { instanceId: inst.id, projectId: hit.project_id, versionId });
        const deps = list.filter((i) => i.dependency).length;
        installed.add(hit.project_id);
        for (const i of list) installed.add(i.projectId);
        toast(t('lib.installedToast', { name: hit.title, instance: inst.name }) + (deps ? t('lib.withDeps', { n: deps }) : ''), '', 'good');
        store.emit('content', inst.id);
      } catch (err) {
        toastError(err);
      } finally {
        busy.delete(hit.project_id);
        const fresh = installButton(hit, { big, versionId });
        btn.replaceWith(fresh);
      }
    });
    return btn;
  }

  function card(hit, index) {
    return h('div.mr-card', { style: { animationDelay: `${(index % 20) * 30}ms` }, onclick: () => openProject(hit) },
      h('div.mr-head',
        picture(hit.icon_url, 'mr-icon', letter(hit.title)),
        h('div', { style: { minWidth: 0, flex: 1 } }, h('div.mr-title', hit.title), h('div.mr-author', hit.author))),
      h('div.mr-desc', hit.description),
      h('div.mr-foot',
        h('span', ic('download'), count(hit.downloads)),
        h('span', ic('heart'), count(hit.follows)),
        h('div.spacer'),
        installButton(hit)));
  }

  async function search(more = false) {
    const my = ++token;
    if (!more) {
      offset = 0;
      clear(results);
      for (let i = 0; i < 6; i++) results.append(h('div.skeleton'));
    }
    moreBtn.hidden = true;
    clear(notice);
    const inst = target();
    if (state.type === 'shader' && inst && inst.loader !== 'fabric') notice.append(h('div.notice', { style: { marginBottom: '14px' } }, ic('info'), h('span', t('lib.vanillaShader'))));
    try {
      const response = await call('mr_search', {
        query: {
          query: state.query,
          projectType: state.type,
          gameVersion: inst?.gameVersion || null,
          loader: inst?.loader === 'fabric' ? 'fabric' : null,
          categories: state.category ? [state.category] : [],
          sort: state.sort,
          offset,
          limit: 24,
        },
      });
      if (my !== token) return;
      if (!more) clear(results);
      total = response.total_hits;
      response.hits.forEach((hit, i) => results.append(card(hit, i)));
      offset += response.hits.length;
      moreBtn.hidden = offset >= total;
      if (!total) {
        results.append(h('div.empty', { style: { gridColumn: '1 / -1' } }, h('div.big-icon', ic('search')), h('h3', t('lib.none')), h('div.small', t('lib.noneText'))));
      }
    } catch (e) {
      if (my !== token) return;
      clear(results).append(h('div.empty', { style: { gridColumn: '1 / -1' } }, h('div.big-icon', ic('globe')), h('h3', t('lib.offline')), h('div.small', errorText(e)),
        h('button.btn', { onclick: () => search() }, ic('refresh'), t('common.retry'))));
    }
  }

  async function openProject(hit) {
    const back = h('div.drawer-back');
    const body = h('div.drawer-body', h('div.skeleton', { style: { minHeight: '120px' } }));
    const close = () => { back.remove(); drawer.remove(); document.removeEventListener('keydown', esc); };
    const esc = (e) => { if (e.key === 'Escape') close(); };
    back.addEventListener('click', close);
    document.addEventListener('keydown', esc);
    const openUrl = (url) => call('open_url', { url }).catch(toastError);
    const drawer = h('div.drawer',
      h('div.drawer-head',
        picture(hit.icon_url, 'mr-icon', letter(hit.title)),
        h('div', { style: { flex: 1, minWidth: 0 } },
          h('h2', { style: { margin: '2px 0 4px' } }, hit.title),
          h('div.small.dim', hit.author),
          h('div.row.wrap', { style: { marginTop: '10px' } },
            h('span.chip', ic('download'), count(hit.downloads)),
            h('span.chip', ic('heart'), count(hit.follows)),
            ...(hit.display_categories || hit.categories || []).slice(0, 4).map((c) => h('span.chip', c)))),
        h('button.btn.ghost.sm.icon', { onclick: close }, ic('close'))),
      body);
    document.body.append(back, drawer);

    try {
      const inst = target();
      const [project, versions] = await Promise.all([
        call('mr_project', { id: hit.project_id }),
        call('mr_versions', { id: hit.project_id, instanceId: inst?.id || null, kind: KIND_OF[state.type] }).catch(() => []),
      ]);
      clear(body);
      body.append(h('div.row', { style: { marginBottom: '16px' } },
        installButton(hit, { big: true }),
        h('button.btn', { onclick: () => openUrl(`https://modrinth.com/${project.project_type}/${project.slug}`) }, ic('external'), t('lib.open')),
        project.source_url ? h('button.btn.ghost', { onclick: () => openUrl(project.source_url) }, t('lib.source')) : null));
      if (project.gallery?.length && store.settings.modrinthImages) {
        const gallery = h('div.gallery');
        for (const img of project.gallery.slice(0, 6)) {
          call('mr_image', { url: img.url }).then((src) => gallery.append(h('img', { src, alt: img.title || '' }))).catch(() => {});
        }
        body.append(gallery);
      }
      body.append(h('h3', { style: { margin: '6px 0 10px' } }, t('lib.versions')));
      const list = h('div.versions');
      if (!versions.length) list.append(h('div.small.dim', t('lib.noVersions', { version: inst?.gameVersion || '', loader: inst ? versionLabel(inst).split(' · ')[1] : '' })));
      for (const v of versions.slice(0, 6)) {
        list.append(h('div.version-row',
          h('div', { style: { flex: 1, minWidth: 0 } }, h('div', { style: { fontWeight: 650 } }, v.name || v.version_number), h('div.small.dim', `${v.version_number} · ${v.game_versions.slice(-3).join(', ')} · ${v.loaders.join(', ')}`)),
          h(`span.chip${v.version_type === 'release' ? '.good' : '.warn'}`, v.version_type),
          installButton(hit, { versionId: v.id })));
      }
      body.append(list, h('h3', { style: { margin: '22px 0 6px' } }, t('lib.description')), renderMarkdown(project.body || project.description, openUrl));
    } catch (e) {
      clear(body).append(h('div.notice', ic('alert'), h('span', errorText(e))));
    }
  }

  searchInput.addEventListener('input', debounce(() => { state.query = searchInput.value.trim(); search(); }, 350));

  root.append(
    h('div.page-head', h('div', h('div.eyebrow', 'Modrinth'), h('h1', t('lib.title')), h('p.muted', { style: { margin: '6px 0 0' } }, t('lib.sub')))),
    h('div.lib-top',
      h('div.search.big', ic('search'), searchInput),
      h('div.row.wrap', typeSwitch, h('div.spacer'), h('span.small.dim', t('lib.for')), instanceSelect, sortSelect),
      cats),
    notice, results, moreBtn,
    h('div.small.dim.row', { style: { justifyContent: 'center', marginTop: '26px' } }, ic('lock'), t('lib.privacy')));
  drawCats();
  if (!store.instances.length) results.append(h('div.empty', { style: { gridColumn: '1 / -1' } }, h('h3', t('lib.noInstance'))));
  refreshInstalled().then(() => search());
  setTimeout(() => searchInput.focus(), 50);
}
