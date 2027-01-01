const { FIELDS, clean, PRESETS, PROFILES, SHARED, STORES, without, presetName, presetSound, cleanAll, siteOf, settingsFor, hostOf, cleanRules, siteKey, origin } = globalThis.SweetSpot;
// The desktop app shows this same panel. It brings its own page for programs and devices.
const APP = globalThis.SweetSpotApp || null;
const t = I18N.t, $ = (id) => document.getElementById(id);
const CH = ['FL', 'FR', 'FC', 'LFE', 'BL', 'BR', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'];
const LAYOUT = globalThis.SweetSpot.NAMES;
const inVu = new Meters($('inBars')), outVu = new Meters($('outBars'));
const TABS = {
  main: [['volume', 'dB'], ['width'], ['limiter'], ['syncDelay', 'ms'], ['levelOn'], ['levelTarget', 'LUFS'], ['levelMax', 'dB'], ['engine'], ['source']],
  upmix: ['#noteFewer', ['upMode'], ['upCenter'], ['upRear'], ['frontInRear'], ['rearInFront'], ['upInvert'], ['upHeight'], ['rearDelay', 'ms']],
  field: ['#noteFewer', ['fsCenter'], ['fsShift'], ['fsDepth'], ['fsWrap', '°'], ['fsFocus'], ['fsFrontSep'], ['fsRearSep']],
  downmix: ['#noteMulti', ['downMode'], ['downFront'], ['downCenter'], ['downRear'], ['downLfe'], ['downInvert'], ['normalize']],
  sub: [['useSub'], ['subVolume'], ['subUpVolume'], ['bassRedir'], ['bassFreq', 'Hz'], ['satIntact']],
  matrix: [],
  rules: [],
};
// Options that are product terms stay untranslated.
const FIXED = { engine_mixer: 'Channel Mixer', engine_matrix: 'Matrix Mixer' };
document.getElementById('version').textContent = chrome.runtime.getManifest().version;
const CAN_CAPTURE = !!chrome.runtime.getManifest().permissions.includes('tabCapture');
if (!CAN_CAPTURE) TABS.main.pop(); // Firefox has one way in, so no choice to show
// `all` is what is stored, `site` the saved site that has its own sound here, `s` what the panel shows.
let all = cleanAll({}), s = all.settings, site = null, rules = cleanRules(), here = {}, tab = null, on = false, view = 'main', os = '';
const bound = [];

const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
const adopt = () => { site = siteOf(all, here.host); s = settingsFor(all, here.host); };
const store = () => { adopt(); refresh(); return chrome.storage.local.set(all); };
// On a site with its own preset, changes to the sound stay on that site.
const change = (k, v) => {
  const next = clean({ ...s, [k]: v });
  if (site && !SHARED.includes(k)) all.siteSound[site].edits[k] = next[k]; else all.settings = { ...all.settings, [k]: next[k] };
  store();
};
const REFS = () => [...all.presets.map((p) => `u:${p.name}`), ...Object.keys(PRESETS)];
const currentRef = () => {
  const now = JSON.stringify(s), fits = (r) => JSON.stringify(clean({ ...s, ...presetSound(r, all.presets) })) === now;
  const own = site && all.siteSound[site].ref;
  return own && fits(own) ? own : REFS().find(fits) || '';
};
const usePreset = (ref) => {
  if (site) all.siteSound[site] = { ref, edits: {} }; else all.settings = clean({ ...all.settings, ...presetSound(ref, all.presets) });
  return store();
};
const presetOptions = () => [
  ...(all.presets.length ? [el('optgroup', { label: t('pr_mine') }, ...all.presets.map((p) => el('option', { value: `u:${p.name}`, textContent: p.name })))] : []),
  ...Object.keys(PRESETS).map((p) => el('option', { value: p, textContent: t(`pr_${p}`) })),
];
const refresh = () => {
  for (const f of bound) f();
  $('profile').value = s.profile;
  $('preset').replaceChildren(el('option', { value: '', textContent: t('pr_custom'), disabled: true }), ...presetOptions());
  $('preset').value = currentRef();
  $('forget').hidden = !$('preset').value.startsWith('u:');
  $('where').hidden = !site;
  if (site) $('where').textContent = t('siteSound', `\u2068${site}\u2069`);
};
const savePreset = () => {
  const name = presetName($('name').value);
  $('name').setAttribute('aria-invalid', !name);
  if (!name) return;
  const mine = { name, sound: without(s, SHARED) }, i = all.presets.findIndex((p) => p.name === name);
  if (i < 0) all.presets.push(mine); else all.presets[i] = mine;
  if (site) all.siteSound[site] = { ref: `u:${name}`, edits: {} };
  $('naming').hidden = true;
  store();
};
const forgetPreset = () => {
  const ref = $('preset').value;
  // What you hear stays; the sites that used it go back to the general sound.
  if (!site) all.settings = clean({ ...all.settings, ...presetSound(ref, all.presets) });
  all.presets = all.presets.filter((p) => `u:${p.name}` !== ref);
  for (const h of Object.keys(all.siteSound)) if (all.siteSound[h].ref === ref) delete all.siteSound[h];
  store();
};

// What the texts of the "?" name: always the words the panel itself uses.
const NAMED = {
  source: ['source_auto', 'source_direct', 'source_capture'], upMode: ['upMode_freesurround', 'upMode_surround', 'upMode_copy', 'upMode_off'],
  upCenter: ['upMode_freesurround', 'fsCenter'], frontInRear: ['upMode_surround'], rearInFront: ['upMode_freesurround'], upInvert: ['upMode_freesurround'],
  downMode: ['downMode_adaptive', 'downMode_standard'],
};
const tip = (k, label = t(k), args = NAMED[k] || []) => Tip(label, t(`h_${k}`, ...args.map((x) => t(x))).replaceAll('|', '\n'));
const lab = (label, q) => el('span', { className: 'lab' }, label, q);

const control = (k, unit = '') => {
  const [def, a, b] = FIELDS[k], id = `f_${k}`;
  if (typeof def === 'boolean') {
    const box = el('input', { type: 'checkbox', id, onchange: () => change(k, box.checked) });
    bound.push(() => { box.checked = s[k]; });
    return el('div', { className: 'check' }, el('label', { className: 'check' }, box, t(k)), tip(k));
  }
  const label = el('label', { htmlFor: id, textContent: t(k) });
  if (Array.isArray(a)) {
    const sel = el('select', { id, onchange: () => change(k, sel.value) }, ...a.map((v) => el('option', { value: v, textContent: FIXED[`${k}_${v}`] || t(`${k}_${v}`) })));
    bound.push(() => { sel.value = s[k]; });
    return el('div', { className: 'row' }, lab(label, tip(k)), sel);
  }
  const step = b - a > 50 ? 1 : b - a > 20 ? 0.5 : 0.01;
  const range = el('input', { type: 'range', min: a, max: b, step, id, oninput: () => change(k, +range.value), ondblclick: () => change(k, def) });
  const num = el('input', { type: 'number', min: a, max: b, step, onchange: () => change(k, num.value === '' ? def : +num.value) });
  num.setAttribute('aria-label', t(k));
  bound.push(() => { range.value = s[k]; if (document.activeElement !== num) num.value = +s[k].toFixed(2); });
  return el('div', { className: 'row' }, lab(label, tip(k)), range, num, el('span', { className: 'unit', textContent: unit }));
};
const matrix = () => {
  const head = el('tr', {}, el('th'), ...CH.slice(0, 8).map((c) => el('th', { textContent: c, scope: 'col' })));
  const rows = CH.map((o, r) => {
    const tr = el('tr', {}, el('th', { textContent: o, scope: 'row' }), ...CH.slice(0, 8).map((i, c) => {
      const inp = el('input', { type: 'number', min: -2, max: 2, step: 0.05 });
      inp.setAttribute('aria-label', `${i} → ${o}`);
      inp.onchange = () => { const m = s.matrix.map((x) => [...x]); m[r][c] = +inp.value || 0; change('matrix', m); };
      bound.push(() => { inp.value = +s.matrix[r][c].toFixed(3); inp.className = s.matrix[r][c] ? '' : 'zero'; });
      return el('td', {}, inp);
    }));
    if (r >= 8) bound.push(() => { tr.hidden = !['s514', 's714', 'headphones'].includes(s.profile); });
    return tr;
  });
  const off = el('p', { className: 'note' });
  bound.push(() => { off.replaceChildren(s.engine === 'matrix' ? t('matrixHint') : t('matrixOff'), ' ', tip('matrix', 'Matrix')); });
  const box = el('input', { type: 'checkbox', onchange: () => change('matrixNormalize', box.checked) });
  bound.push(() => { box.checked = s.matrixNormalize; });
  return [off, el('table', {}, head, ...rows), el('label', { className: 'check' }, box, t('normalize'))];
};
const ALL = { origins: ['<all_urls>'] };
const pick = (values, get, set) => {
  const sel = el('select', { onchange: () => set(sel.value) }, ...values.map((v) => el('option', { value: v, textContent: t(`rule_${v || 'auto'}`) })));
  bound.push(() => { sel.value = get(); });
  return sel;
};
const labelled = (key, sel) => { sel.id = `r_${key}`; return el('div', { className: 'row' }, el('label', { htmlFor: sel.id, textContent: t(key) }), sel); };
// What the browser must allow for the saved choices to work without a click. The request needs the
// click that is being handled, so call this before waiting for anything.
const needed = () => (rules.other === 'on' || here.lock === 'on' ? ALL : { origins: Object.keys(rules.sites).filter((h) => rules.sites[h] === 'on').map(origin) });
const allow = () => { const want = needed(); return want.origins.length ? chrome.permissions.request(want).catch(() => false) : Promise.resolve(true); };
const saveSite = (host, value) => {
  if (value) rules.sites[host] = value; else delete rules.sites[host];
  if (value === 'on') allow();
  return ask('site', { host, value }).then(reload);
};
const reload = async () => {
  const raw = await chrome.storage.local.get([...STORES, 'rules']);
  rules = cleanRules(raw.rules); all = cleanAll(raw);
  here = (tab !== null && await ask('choice').catch(() => null)) || {};
  adopt();
  refresh();
};
const automatic = () => {
  const key = () => (here.host && siteKey(rules, here.host)) || here.host;
  const siteSoundKey = () => site || here.host;
  const onSite = pick(['', 'on', 'off'], () => rules.sites[key()] || '', (v) => saveSite(key(), v));
  const lock = pick(['', 'on', 'off'], () => here.lock || '', (v) => { here.lock = v || null; if (v === 'on') allow(); ask('lock', { value: v || null }).then(reload); });
  const other = pick(['manual', 'on'], () => rules.other, (v) => { rules.other = v; if (v === 'on') allow(); chrome.storage.local.set({ rules }).then(reload); });
  const sound = el('select', { onchange: () => { const k = siteSoundKey(); if (sound.value) all.siteSound[k] = { ref: sound.value, edits: {} }; else delete all.siteSound[k]; store(); } });
  bound.push(() => {
    sound.replaceChildren(el('option', { value: '', textContent: t('rulePreset_none') }), ...presetOptions());
    sound.value = site ? all.siteSound[site].ref : '';
    onSite.disabled = sound.disabled = !here.host; lock.disabled = tab === null;
  });
  const grant = el('button', { type: 'button', textContent: t('ruleAllow'), onclick: () => allow().then(refresh) });
  const access = el('p', { className: 'note grant', hidden: true }, el('span', { textContent: t('ruleAccess') }), grant);
  bound.push(async () => { const want = needed(); access.hidden = !want.origins.length || await chrome.permissions.contains(want).catch(() => true); });
  const list = el('ul', { id: 'sites' });
  bound.push(() => {
    list.replaceChildren(...[...new Set([...Object.keys(rules.sites), ...Object.keys(all.siteSound)])].sort().map((h) => {
      const sel = el('select', { onchange: () => saveSite(h, sel.value) }, ...['', 'on', 'off'].map((v) => el('option', { value: v, textContent: t(`rule_${v || 'auto'}`) })));
      sel.value = rules.sites[h] || ''; sel.setAttribute('aria-label', h);
      const del = el('button', { type: 'button', textContent: '✕', title: t('ruleRemove'), onclick: async () => { if (all.siteSound[h]) { delete all.siteSound[h]; await store(); } saveSite(h, ''); } });
      del.setAttribute('aria-label', `${t('ruleRemove')} ${h}`);
      const own = all.siteSound[h], ref = own && own.ref;
      const label = el('bdi', { textContent: h, title: h });
      if (own) label.append(el('small', { textContent: (ref.startsWith('u:') ? ref.slice(2) : t(`pr_${ref}`)) + (Object.keys(own.edits).length ? ' *' : '') }));
      return el('li', {}, label, sel, del);
    }));
  });
  const name = el('input', { type: 'text', placeholder: 'example.com', spellcheck: false, dir: 'ltr' });
  name.setAttribute('aria-label', t('ruleList'));
  const how = el('select', {}, ...['off', 'on'].map((v) => el('option', { value: v, textContent: t(`rule_${v}`) })));
  how.setAttribute('aria-label', t('ruleList'));
  const add = el('form', { className: 'row', onsubmit: (e) => {
    e.preventDefault();
    const h = hostOf(name.value);
    name.setAttribute('aria-invalid', !h);
    if (h) { name.value = ''; saveSite(h, how.value); }
  } }, name, how, el('button', { type: 'submit', textContent: t('ruleAdd') }));
  return [labelled('ruleSite', onSite), labelled('rulePreset', sound), labelled('ruleTab', lock), labelled('ruleOther', other), el('p', { className: 'note', textContent: t('ruleTabHint') }), access,
    el('h2', { textContent: t('ruleList') }), add, list];
};
const allSites = () => {
  const box = el('input', { type: 'checkbox' });
  bound.push(async () => { box.checked = await chrome.permissions.contains(ALL); });
  box.onchange = async () => { await (box.checked ? chrome.permissions.request(ALL) : chrome.permissions.remove(ALL)).catch(() => false); refresh(); };
  return el('label', { className: 'check' }, box, t('allSites'));
};
const show = (v) => {
  view = v;
  for (const b of $('tabs').children) { const me = b.dataset.v === v; b.setAttribute('aria-selected', me); b.tabIndex = me ? 0 : -1; }
  for (const p of $('panels').children) p.hidden = p.dataset.v !== v;
};
const build = () => {
  bound.length = 0;
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  $('profile').replaceChildren(...['speakers', 'headphones'].map((g) => el('optgroup', { label: t(`grp_${g}`) }, ...Object.keys(PROFILES).filter((p) => PROFILES[p].group === g).map((p) => el('option', { value: p, textContent: t(`p_${p}`) })))));
  $('ab').title = t('abTitle'); $('ab').setAttribute('aria-label', t('abTitle')); $('keep').title = t('presetSave'); $('keep').setAttribute('aria-label', t('presetSave'));
  $('forget').title = t('presetDelete'); $('forget').setAttribute('aria-label', t('presetDelete')); $('name').placeholder = t('presetName'); $('name').setAttribute('aria-label', t('presetName'));
  for (const [id, k] of [['profile', 'device'], ['preset', 'preset']]) { const box = $(id).parentElement.querySelector('.lab'); box.replaceChildren(box.querySelector('label'), tip(id, t(k))); }
  $('metersTip').replaceChildren(tip('meters', 'VU'));
  $('tabs').replaceChildren(...Object.keys(TABS).map((v) => { const b = el('button', { type: 'button', textContent: t(APP && v === 'rules' ? 'tab_apps' : `tab_${v}`), onclick: () => show(v) }); b.setAttribute('role', 'tab'); b.dataset.v = v; return b; }));
  $('panels').replaceChildren(...Object.entries(TABS).map(([v, list]) => {
    const kids = v === 'matrix' ? matrix() : v === 'rules' ? (APP ? APP.programs({ el, t, bound, lab, tip }) : automatic()) : list.map((x) => (typeof x === 'string' ? el('p', { className: 'note', textContent: t(x.slice(1)) }) : control(...x)));
    if (v === 'main') kids.push(...(APP ? APP.devices({ el, t, bound, lab, tip }) : [allSites()]));
    const p = el('section', {}, ...kids); p.setAttribute('role', 'tabpanel'); p.dataset.v = v; return p;
  }));
  show(view);
  refresh();
  power(on);
};
const power = (v) => { on = v; $('power').textContent = t(v ? 'turnOff' : 'turnOn'); $('power').setAttribute('aria-pressed', v); };
const say = (text, warn = false) => { if ($('status').textContent !== text) $('status').textContent = text; $('status').className = warn ? 'warn' : ''; };
let error = null;
const ask = (cmd, more) => chrome.runtime.sendMessage({ to: 'background', cmd, tabId: tab, ...more });
const poll = async () => {
  const st = tab === null ? null : await ask('status').catch(() => null);
  if (on !== !!st) power(!!st);
  const m = st && st.meter, r = st && st.route;
  $('srcN').textContent = m && m.srcN ? LAYOUT[m.srcN] || m.srcN : '–';
  $('outN').textContent = r ? (r.virtual ? `${LAYOUT[r.bus]} → 2.0` : r.name) : '–';
  const word = m ? { upmix: 'Upmix', downmix: 'Downmix', matrix: 'Matrix Mixer', pass: '=' }[m.kind] : '';
  const gain = m && m.level !== null && m.level !== undefined ? `${m.level > 0 ? '+' : ''}${m.level.toFixed(1)} dB` : '';
  const late = m ? Math.round((m.delay || 0) + s.syncDelay) : 0;
  $('kind').replaceChildren(word, ...[gain, late ? `${t('calDelay')} ${late} ms` : ''].filter(Boolean).map((x) => el('small', { textContent: x })));
  inVu.draw(m && m.input); outVu.draw(m && m.output, r && r.speakers);
  $('ab').setAttribute('aria-pressed', !!(st && st.bypass));
  if (APP && !error) return say(...APP.say(t, st));
  if (!st) return say(t(error || (here.on === false && ['site', 'lock'].includes(here.why) ? 'stRuleOff' : 'stIdle')), !!error);
  if (st.bypass) return say(t('stBypass'), true);
  if (st.refused) return say(t('stNoMedia'), true);
  if (st.idle) return say(t('stReady'));
  if (st.waiting) return say(t('stWaiting'), true);
  if (st.silent) return say(t(CAN_CAPTURE ? 'stSilent' : 'stSilentFx'), true);
  if (r && r.short) return say(t('stShort', LAYOUT[r.max] || r.max, r.name) + (r.max < 8 && { linux: ` ${t('stLinux')}`, win: ` ${t('stWindows')}` }[os] || ''), true);
  if (r && r.virtual && r.max >= 6) return say(t('stDouble', LAYOUT[r.max] || r.max), true);
  if (m && m.kind === 'pass' && !r.virtual && m.srcN) return say(t('stPass'));
  say(t(st.mode === 'direct' ? 'stDirect' : 'stCapture'));
};

(async () => {
  const saved = await chrome.storage.local.get('lang');
  await I18N.load(saved.lang);
  os = (await chrome.runtime.getPlatformInfo()).os;
  const [active] = await chrome.tabs.query({ active: true, currentWindow: true });
  tab = active ? active.id : null;
  await reload();
  $('lang').replaceChildren(el('option', { value: '', textContent: 'Auto' }), ...Object.entries(I18N.LANGS).map(([v, n]) => el('option', { value: v, textContent: n })));
  $('lang').value = saved.lang || '';
  $('lang').onchange = async () => { await chrome.storage.local.set({ lang: $('lang').value }); await I18N.load($('lang').value); build(); poll(); };
  $('profile').onchange = () => change('profile', $('profile').value);
  $('preset').onchange = () => usePreset($('preset').value);
  $('keep').onclick = () => { const v = $('preset').value; $('naming').hidden = !$('naming').hidden; $('name').value = v.startsWith('u:') ? v.slice(2) : ''; if (!$('naming').hidden) $('name').focus(); };
  $('naming').onsubmit = (e) => { e.preventDefault(); savePreset(); };
  $('forget').onclick = forgetPreset;
  $('ab').onclick = async () => { await ask('compare').catch(() => null); await reload(); poll(); };
  $('power').onclick = async () => {
    $('power').disabled = true; error = null;
    const r = await ask(on ? 'stop' : 'start').catch(() => ({ error: 'unsupported' }));
    if (r && r.error) error = { nodirect: 'stNoDirect', nomedia: 'stNoMedia' }[r.error] || 'stUnsupported';
    $('power').disabled = false; await reload(); poll();
  };
  $('reset').onclick = () => { if (site) all.siteSound[site].edits = {}; else all.settings = clean({ profile: s.profile }); store(); };
  $('export').onclick = () => {
    const text = JSON.stringify({ ...all.settings, rules, presets: all.presets, siteSound: all.siteSound, calibration: all.calibration }, null, 2);
    if (APP) return APP.save(text);
    el('a', { href: URL.createObjectURL(new Blob([text], { type: 'application/json' })), download: 'sweet-spot.json' }).click();
  };
  $('vu').onclick = () => chrome.windows.create({ url: chrome.runtime.getURL(`ui/vu.html?tab=${tab}`), type: 'popup', width: 640, height: 360 });
  $('test').onclick = () => chrome.tabs.create({ url: chrome.runtime.getURL('ui/test.html') });
  $('import').onclick = () => $('file').click();
  $('file').onchange = async () => { try { const data = JSON.parse(await $('file').files[0].text()); if (!data || typeof data !== 'object') throw 0; const got = { settings: clean(data) }; for (const k of ['presets', 'siteSound', 'calibration']) if (data[k]) got[k] = cleanAll(data)[k]; if (data.rules) got.rules = cleanRules(data.rules); await chrome.storage.local.set(got); await reload(); error = null; } catch { error = 'stBadFile'; } $('file').value = ''; poll(); };
  $('tabs').onkeydown = (e) => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (!d) return; const l = Object.keys(TABS), rtl = document.documentElement.dir === 'rtl' ? -1 : 1; show(l[(l.indexOf(view) + d * rtl + l.length) % l.length]); $('tabs').querySelector('[aria-selected=true]').focus(); };
  build();
  if (APP) APP.changed(reload); // another output device, with a profile of its own
  poll(); setInterval(poll, 100);
})();
