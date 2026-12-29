// The extension's page for testing and calibrating speakers, played by the app's engine.
const NS = globalThis.SweetSpot, $ = (id) => document.getElementById(id), t = I18N.t;
const { invoke } = window.__TAURI__.core;
const PADS = ['FL', 'FC', 'FR', 'SL', 'LFE', 'SR'];
const out = new Meters($('out'));
let all, route = null, playing = null, shown = '', timer = null;

const quiet = () => { if (playing) playing.setAttribute('aria-pressed', false); playing = null; return invoke('tone', { stage: null, speaker: '' }); };
const uncycle = () => { clearInterval(timer); timer = null; $('cycle').setAttribute('aria-pressed', false); };
const play = async (btn, stage, speaker) => {
  const same = playing === btn;
  await quiet();
  if (same) return;
  playing = btn; btn.setAttribute('aria-pressed', true);
  await invoke('tone', { stage, speaker });
};
const pair = (name) => (all.calibration[all.settings.profile] || {})[name] || [0, 0];
const setPair = (name, i, v) => {
  const p = all.settings.profile, now = [...pair(name)];
  now[i] = v;
  all.calibration = NS.cleanCalibration({ ...all.calibration, [p]: { ...all.calibration[p], [name]: now } });
  chrome.storage.local.set({ calibration: all.calibration });
};
const cell = (name, i, [min, max], step, label) => {
  const make = (type) => { const e = Object.assign(document.createElement('input'), { type, min, max, step }); e.value = pair(name)[i]; e.setAttribute('aria-label', `${name}: ${label}`); return e; };
  const range = make('range'), num = make('number');
  const set = (v) => { const x = Math.min(max, Math.max(min, +v || 0)); range.value = num.value = x; setPair(name, i, x); };
  range.oninput = () => set(range.value); range.ondblclick = () => set(0); num.onchange = () => set(num.value);
  return [range, num].map((e) => { const td = document.createElement('td'); td.append(e); return td; });
};
const table = () => {
  const head = document.createElement('tr');
  for (const [text, span] of [['', 1], [`${t('calLevel')} (dB)`, 2], [`${t('calDelay')} (ms)`, 2]]) { const th = document.createElement('th'); th.textContent = text; th.colSpan = span; head.append(th); }
  $('cal').replaceChildren(head, ...route.ends.map((name) => {
    const tr = document.createElement('tr'), td = document.createElement('td'), b = document.createElement('button');
    b.type = 'button'; b.textContent = name; b.setAttribute('aria-pressed', false);
    b.onclick = () => { uncycle(); play(b, 'speaker', name); };
    td.append(b);
    tr.append(td, ...cell(name, 0, NS.TRIM, 0.5, t('calLevel')), ...cell(name, 1, NS.DELAY, 0.1, t('calDelay')));
    return tr;
  }));
  $('calFor').textContent = t('calFor', t(`p_${all.settings.profile}`));
};
$('cycle').onclick = () => {
  if (timer) { uncycle(); return quiet(); }
  const list = [...$('cal').querySelectorAll('button')];
  let i = 0;
  const next = () => { const b = list[i++ % list.length]; if (b) play(b, 'speaker', b.textContent); };
  $('cycle').setAttribute('aria-pressed', true);
  timer = setInterval(next, 1500); next();
};
$('calReset').onclick = () => { delete all.calibration[all.settings.profile]; chrome.storage.local.set({ calibration: all.calibration }); table(); };
const poll = async () => {
  const s = await invoke('state').catch(() => null), st = s && s.status;
  if (st) {
    route = st.route;
    $('route').textContent = `5.1 → ${route.virtual ? `${NS.NAMES[route.bus]} → 2.0` : route.name}`;
    const key = `${all.settings.profile} ${route.ends}`;
    if (key !== shown) { shown = key; uncycle(); quiet(); table(); }
    out.draw(st.meter.output, route.speakers);
  }
  setTimeout(poll, 80);
};
(async () => {
  await I18N.load((await chrome.storage.local.get('lang')).lang);
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  document.title = `Sweet Spot: ${t('testTitle')}`;
  const read = async () => NS.cleanAll(await chrome.storage.local.get(NS.STORES));
  all = await read();
  chrome.storage.onChanged.addListener(async () => { all = await read(); });
  // Tones are played by the engine, so it has to run while this page is open.
  if (!(await invoke('state')).on) await invoke('power', { on: true, borrowed: true });
  for (const name of PADS) {
    const b = document.createElement('button');
    b.type = 'button'; b.textContent = name; b.setAttribute('aria-pressed', false);
    b.onclick = () => { uncycle(); play(b, 'source', name); };
    $('pads').append(b);
  }
  poll();
})();
