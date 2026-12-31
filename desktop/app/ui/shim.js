// Stands in for the browser: the panel is the extension's own, and asks for these few functions.
(() => {
  const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
  const listeners = [];
  let state = null; // what the engine said last
  const params = async (store) => { const NS = globalThis.SweetSpot; if (NS.paramsFor) await invoke('params', { params: NS.paramsFor(NS.cleanAll(store)) }); };
  const pick = (all, keys) => {
    if (keys === undefined || keys === null) return all;
    if (typeof keys === 'string') keys = [keys];
    return Object.fromEntries(keys.filter((k) => k in all).map((k) => [k, all[k]]));
  };
  const get = async (keys) => pick(await invoke('stored'), keys);
  const set = async (some) => { await invoke('store', { some }); await params(await invoke('stored')); };
  listen('store', ({ payload }) => { const c = Object.fromEntries(payload.map((k) => [k, {}])); for (const f of listeners) f(c, 'local'); });
  const shape = (s) => s.status && { meter: s.status.meter, route: s.status.route, bypass: s.bypass, mode: 'app' };
  const commands = {
    status: async () => { state = await invoke('state'); redraw(); return state.on ? shape(state) || { route: null, meter: null, bypass: state.bypass } : null; },
    start: async () => { await invoke('power', { on: true }); return {}; },
    stop: async () => { await invoke('power', { on: false }); return {}; },
    compare: () => invoke('compare'),
    choice: async () => ({ host: null, on: null }),
  };
  const page = (url) => /(\w+)\.html/.exec(url)[1];
  const open = ({ url }) => invoke('window', { page: page(url) });
  globalThis.chrome = {
    runtime: {
      getManifest: () => ({ permissions: [] }), getURL: (p) => `/${p}`, getPlatformInfo: async () => ({ os: 'app' }),
      sendMessage: async ({ cmd }) => (commands[cmd] ? commands[cmd]() : null),
    },
    i18n: { getUILanguage: () => navigator.language },
    storage: { local: { get, set }, onChanged: { addListener: (f) => listeners.push(f) } },
    permissions: { contains: async () => true, request: async () => true, remove: async () => true },
    tabs: { query: async () => [{ id: 0 }], create: open }, windows: { create: open },
  };

  // Lists that follow the engine: rebuilt only when their content changes, and never under the pointer.
  const live = [];
  const redraw = () => { for (const l of live.splice(0)) {
    // Lists of a panel that has been rebuilt since are forgotten.
    if (l.seen && !l.box.isConnected) continue;
    live.push(l);
    if (!(l.seen = l.box.isConnected)) continue;
     const key = JSON.stringify(l.key()); if (key !== l.last && !(document.activeElement && l.box.contains(document.activeElement))) { l.last = key; l.draw(); }
  } };
  const follow = (box, key, draw) => { live.push({ box, key, draw }); return box; };
  let setup = { others: true, apps: {}, output: null, capture: null, share: false };
  const save = (more) => { setup = { ...setup, ...more }; return invoke('store', { some: { app: setup } }); };
  const loadSetup = async () => { const { app } = await get('app'); setup = { ...setup, ...app }; };
  const snap = () => (state && state.system) || { devices: [], apps: [] };

  globalThis.SweetSpotApp = {
    programs({ el, t }) {
      const others = el('select', { id: 'r_others', onchange: () => save({ others: others.value === 'on' }) }, ...['on', 'off'].map((v) => el('option', { value: v, textContent: t(`rule_${v}`) })));
      loadSetup().then(() => { others.value = setup.others ? 'on' : 'off'; redraw(); });
      const list = el('ul', { id: 'sites', className: 'apps' });
      follow(list, () => [snap().apps, setup.apps], () => list.replaceChildren(...programsNow().map((a) => {
        const sel = el('select', { onchange: () => { const apps = { ...setup.apps }; if (sel.value) apps[a.id] = sel.value === 'on'; else delete apps[a.id]; save({ apps }); sel.blur(); } }, ...['', 'on', 'off'].map((v) => el('option', { value: v, textContent: t(`rule_${v || 'auto'}`) })));
        sel.value = a.id in setup.apps ? (setup.apps[a.id] ? 'on' : 'off') : ''; sel.setAttribute('aria-label', a.name);
        return el('li', {}, el('bdi', { textContent: (a.playing ? '♪ ' : '') + a.name, title: a.name }), sel);
      })));
      return [el('div', { className: 'row' }, el('label', { htmlFor: 'r_others', textContent: t('appOthers') }), others), list, el('p', { className: 'note', textContent: t('appHint') }), el('p', { className: 'note', textContent: t('appTwice') })];
    },
    devices({ el, t }) {
      const row = (id, key, sel) => { sel.id = id; return el('div', { className: 'row' }, el('label', { htmlFor: id, textContent: t(key) }), sel); };
      const chooser = (field, first, fits) => {
        const sel = el('select', { onchange: () => { save({ [field]: sel.value || null }); sel.blur(); } });
        return follow(sel, () => [snap().devices, setup[field]], () => {
          const now = snap().devices, gone = setup[field] && !now.some((d) => d.id === setup[field]);
          sel.replaceChildren(el('option', { value: '', textContent: t(first) }), ...now.filter((d) => fits(d) || d.id === setup[field]).map((d) => el('option', { value: d.id, textContent: `${d.name} (${globalThis.SweetSpot.NAMES[d.channels] || d.channels})` })), ...(gone ? [el('option', { value: setup[field], textContent: '…' })] : []));
          sel.value = setup[field] || '';
        });
      };
      const out = [row('d_out', 'outDevice', chooser('output', 'outSystem', (d) => !d.cable))];
      if (state && state.os !== 'linux') out.push(row('d_cap', 'capDevice', chooser('capture', 'capAuto', () => true)));
      if (state && state.os === 'windows') {
        const share = el('select', { onchange: () => save({ share: share.value === 'yes' }) }, el('option', { value: 'no', textContent: t('shareNo') }), el('option', { value: 'yes', textContent: t('shareYes') }));
        loadSetup().then(() => { share.value = setup.share ? 'yes' : 'no'; });
        out.push(row('d_share', 'shareTitle', share), el('p', { className: 'note', textContent: t('shareNote') }));
      }
      const auto = el('input', { type: 'checkbox', onchange: () => invoke('autostart', { on: auto.checked }).then((v) => { auto.checked = v; }) });
      invoke('autostart', {}).then((v) => { auto.checked = v; }).catch(() => {});
      out.push(el('label', { className: 'check' }, auto, t('autostart')));
      return out;
    },
    say(t, st) {
      const p = snap().problem, NAMES = globalThis.SweetSpot.NAMES;
      if (!st) return [t('stAppOff'), false];
      if (p && p.what === 'busy') return [t(setup.share ? 'stBusyTry' : 'stBusy', p.detail ? ` (${p.detail})` : ''), !!setup.share];
      if (p) return [t({ service: 'stService', permission: 'stPermission', output: 'stNoOutput', apps: 'stApps' }[p.what], p.detail || ''), true];
      const { route: r, meter: m } = st;
      if (st.bypass) return [t('stBypass'), true];
      if (r && r.short) return [t('stShortApp', NAMES[r.max] || r.max, r.name), true];
      if (r && r.virtual && r.max >= 6) return [t('stDouble', NAMES[r.max] || r.max), true];
      if (m && m.kind === 'pass' && r && !r.virtual && m.srcN) return [t('stPass'), false];
      return [t('stApp'), false];
    },
    changed: (f) => listen('device', f),
    save: (text) => invoke('save', { text }),
  };
  // Programs with a rule stay listed even when they are not running.
  const programsNow = () => { const a = snap().apps; return [...a, ...Object.keys(setup.apps).filter((id) => !a.some((x) => x.id === id)).map((id) => ({ id, name: id, playing: false }))]; };
  document.documentElement.classList.add('app');
  // The engine needs the settings in the form the panel computes: hand them over once at the start.
  addEventListener('DOMContentLoaded', async () => { state = await invoke('state'); await params(await invoke('stored')); });
  globalThis.SweetSpotReady = invoke('state').then((s) => { state = s; });
})();
