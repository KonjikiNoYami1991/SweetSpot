// Top: a 5.1 source, one channel at a time, through the same engine the tabs use.
// Bottom: noise straight to each real speaker, to calibrate level and delay by ear.
const NS = globalThis.SweetSpot, $ = (id) => document.getElementById(id), t = I18N.t;
const PADS = [['FL', 0], ['FC', 2], ['FR', 1], ['SL', 4], ['LFE', 3], ['SR', 5]];
const out = new Meters($('out'));
let ctx, chain, all, noises, playing = null, shown = '', timer = null;

const noise = (low) => {
  const n = ctx.sampleRate * 2, b = ctx.createBuffer(1, n, ctx.sampleRate), d = b.getChannelData(0);
  let p0 = 0, p1 = 0, p2 = 0;
  const k = 1 - Math.exp(-2 * Math.PI * 80 / ctx.sampleRate);
  for (let i = 0; i < n; i++) {
    const w = Math.random() * 2 - 1;
    if (low) { p0 += k * (w - p0); p1 += k * (p0 - p1); d[i] = p1 * 6; }
    else { p0 = 0.99765 * p0 + w * 0.099046; p1 = 0.963 * p1 + w * 0.2965164; p2 = 0.57 * p2 + w * 1.0526913; d[i] = (p0 + p1 + p2 + w * 0.1848) * 0.05; }
  }
  return b;
};
const silence = () => { if (playing) { playing.node.stop(); playing.node.disconnect(); playing.merger.disconnect(); playing.btn.setAttribute('aria-pressed', false); playing = null; } };
const uncycle = () => { clearInterval(timer); timer = null; $('cycle').setAttribute('aria-pressed', false); };
// Feeds one channel of a stream of `n` channels into `into`.
const play = async (btn, ch, n, low, into) => {
  const same = playing && playing.btn === btn;
  silence();
  if (same) return;
  await ctx.resume();
  const node = ctx.createBufferSource(), merger = ctx.createChannelMerger(n);
  node.buffer = low ? noises.low : noises.full; node.loop = true;
  node.connect(merger, 0, ch); merger.connect(into); node.start();
  playing = { btn, node, merger };
  btn.setAttribute('aria-pressed', true);
};
const speaker = (btn, name) => play(btn, NS.CHANNELS[chain.route.device].indexOf(name), chain.route.device, name === 'LFE', chain.limiter);

const pair = (name) => (all.calibration[all.settings.profile] || {})[name] || [0, 0];
const setPair = (name, i, v) => {
  const p = all.settings.profile, now = [...pair(name)];
  now[i] = v;
  all.calibration = NS.cleanCalibration({ ...all.calibration, [p]: { ...all.calibration[p], [name]: now } });
  chrome.storage.local.set({ calibration: all.calibration });
};
const cell = (name, i, [min, max], step, label) => {
  const td = document.createElement('td'), range = document.createElement('input'), num = document.createElement('input');
  Object.assign(range, { type: 'range', min, max, step }); Object.assign(num, { type: 'number', min, max, step });
  for (const e of [range, num]) { e.value = pair(name)[i]; e.setAttribute('aria-label', `${name}: ${label}`); }
  const set = (v) => { const x = Math.min(max, Math.max(min, +v || 0)); range.value = num.value = x; setPair(name, i, x); };
  range.oninput = () => set(range.value); range.ondblclick = () => set(0); num.onchange = () => set(num.value);
  const td2 = document.createElement('td');
  td.append(range); td2.append(num);
  return [td, td2];
};
const table = () => { silence();
  const head = document.createElement('tr');
  for (const [text, span] of [['', 1], [`${t('calLevel')} (dB)`, 2], [`${t('calDelay')} (ms)`, 2]]) { const th = document.createElement('th'); th.textContent = text; th.colSpan = span; head.append(th); }
  $('cal').replaceChildren(head, ...chain.route.ends.map((name) => {
    const tr = document.createElement('tr'), td = document.createElement('td'), b = document.createElement('button');
    b.type = 'button'; b.textContent = name; b.setAttribute('aria-pressed', false);
    b.onclick = () => { uncycle(); speaker(b, name); };
    td.append(b);
    tr.append(td, ...cell(name, 0, NS.TRIM, 0.5, t('calLevel')), ...cell(name, 1, NS.DELAY, 0.1, t('calDelay')));
    return tr;
  }));
  $('calFor').textContent = t('calFor', t(`p_${all.settings.profile}`));
};
const show = () => {
  const r = chain.route, key = `${all.settings.profile} ${r.ends}`;
  $('route').textContent = `5.1 → ${r.virtual ? `${NS.NAMES[r.bus]} → 2.0` : r.name}`;
  if (key !== shown) { shown = key; uncycle(); silence(); table(); }
};
$('cycle').onclick = () => {
  if (timer) { uncycle(); return silence(); }
  const list = [...$('cal').querySelectorAll('button')];
  let i = 0;
  const next = () => { silence(); speaker(list[i % list.length], list[i % list.length].textContent); i++; };
  $('cycle').setAttribute('aria-pressed', true);
  timer = setInterval(next, 1500); next();
};
$('calReset').onclick = () => { delete all.calibration[all.settings.profile]; chrome.storage.local.set({ calibration: all.calibration }); table(); };

(async () => {
  await I18N.load((await chrome.storage.local.get('lang')).lang);
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  document.title = `Sweet Spot: ${t('testTitle')}`;
  all = await NS.stored();
  ctx = new AudioContext();
  await NS.load(ctx);
  chain = new NS.Chain(ctx, NS.paramsFor(all));
  noises = { full: noise(false), low: noise(true) };
  chain.onmeter = (m) => { show(); out.draw(m.output, chain.route.speakers); };
  NS.onStored((now) => { all = now; chain.update(NS.paramsFor(all)); show(); });
  for (const [name, ch] of PADS) {
    const b = document.createElement('button');
    b.type = 'button'; b.textContent = name; b.setAttribute('aria-pressed', false);
    b.onclick = () => { uncycle(); play(b, ch, 6, ch === 3, chain.input); };
    $('pads').append(b);
  }
  show();
})();
