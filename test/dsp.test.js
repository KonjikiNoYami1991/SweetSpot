// node --test test/dsp.test.js
const test = require('node:test'), assert = require('node:assert');
require('../lib/defaults.js');
const { Meter, MixEngine, Limiter, FFT } = require('../lib/worklet.js');
const { defaults, clean, route } = globalThis.SweetSpot;
const SR = 48000;
const run = (over, inN, outN, gen, secs = 0.6) => {
  const e = new MixEngine(SR, { ...defaults(), ...over }, outN), T = Math.floor(secs * SR / 128);
  const out = Array.from({ length: outN }, () => new Float32Array(T * 128));
  for (let b = 0; b < T; b++) {
    const i = Array.from({ length: inN }, (_, c) => Float32Array.from({ length: 128 }, (_, k) => gen(c, b * 128 + k)));
    const o = Array.from({ length: outN }, () => new Float32Array(128));
    e.process(i, o, 128); o.forEach((x, c) => out[c].set(x, b * 128));
  }
  return Object.assign(out.map((x) => { const h = x.subarray(x.length >> 1); return Math.sqrt(h.reduce((a, v) => a + v * v, 0) / h.length); }), { raw: out, kind: e.kind });
};
const tone = (f, t, a = 0.5) => a * Math.sin(2 * Math.PI * f * t / SR);
const only = (ch, f = 1000) => (c, t) => (c === ch ? tone(f, t) : 0);
const RMS = 0.5 * Math.SQRT1_2;
const near = (a, b, tol = 0.02) => assert.ok(Math.abs(a - b) <= tol * RMS + 1e-6, `${a / RMS} vs ${b / RMS}`);
let seed = 1; const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 1073741824 - 1; };

test('fft round trip', () => {
  const f = new FFT(256), x = Float64Array.from({ length: 256 }, rnd), re = x.slice(), im = new Float64Array(256);
  f.run(re, im, -1); f.run(re, im, 1); x.forEach((v, i) => assert.ok(Math.abs(re[i] / 256 - v) < 1e-10));
});
test('5.1 to stereo uses the requested coefficients', () => {
  const o = { normalize: false, downCenter: 0.9, downRear: 0.4, downLfe: 0.3 };
  const want = [[1, 0], [0, 1], [0.9, 0.9], [0.3, 0.3], [0.4, 0], [0, 0.4]];
  want.forEach(([l, r], c) => { const y = run(o, 6, 2, only(c, 60)); near(y[0], l * RMS); near(y[1], r * RMS); });
  assert.equal(run(o, 6, 2, only(0)).kind, 'downmix');
});
test('normalisation prevents clipping but keeps ratios', () => {
  const y = run({}, 6, 2, (c, t) => tone(500, t, 1)); assert.ok(Math.max(...y.raw[0]) <= 1.0001);
  near(run({}, 6, 2, only(2))[0] / run({}, 6, 2, only(0))[0] * RMS, 0.71 * RMS);
});
test('7.1 to 5.1 folds the backs into the surrounds', () => { const y = run({ normalize: false }, 8, 6, only(4)); near(y[4], Math.SQRT1_2 * RMS); near(y[0], 0); });
test('stereo to stereo is bit-transparent', () => {
  const y = run({}, 2, 2, (c, t) => tone(300 + c * 70, t)); assert.equal(y.kind, 'pass');
  for (let t = 0; t < 2000; t++) assert.ok(Math.abs(y.raw[1][t] - tone(370, t)) < 1e-6);
});
test('mono plays on both stereo speakers', () => { const y = run({}, 1, 2, only(0)); near(y[0], RMS); near(y[1], RMS); });
test('sound field: centred voice goes to centre, hard left stays left', () => {
  const o = { fsCenter: 1, useSub: false };
  let y = run(o, 2, 6, (c, t) => tone(1000, t)); near(y[2], RMS * Math.SQRT2, 0.05); assert.ok(y[0] < 0.03 * RMS && y[4] < 0.03 * RMS);
  y = run(o, 2, 6, only(0)); near(y[0], RMS, 0.05); assert.ok(y[1] < 0.03 * RMS && y[4] < 0.05 * RMS);
});
test('sound field: anti-phase goes to the rear', () => {
  const y = run({ useSub: false, upRear: 1 }, 2, 6, (c, t) => (c ? -1 : 1) * tone(1000, t)); assert.ok(y[4] > 5 * y[0] && y[5] > 5 * y[1]);
});
test('sound field: diffuse sound reaches surrounds and heights, energy is kept', () => {
  const y = run({ useSub: false, upRear: 1, upHeight: 0 }, 2, 6, () => rnd() * 0.3, 1.5), e = y.reduce((a, v) => a + v * v, 0);
  assert.ok(Math.abs(10 * Math.log10(e / (2 * 0.03))) < 1, `energy ${10 * Math.log10(e / 0.06)} dB`); assert.ok(y[4] > 0.05);
  const z = run({ upHeight: 1 }, 2, 10, () => rnd() * 0.3, 1.5); assert.ok(z[6] > 0.02 && z[9] > 0.02);
});
test('copy and surround upmix', () => {
  let y = run({ upMode: 'copy', upRear: 1 }, 2, 6, only(0)); near(y[4], RMS); near(y[5], 0);
  y = run({ upMode: 'surround', frontInRear: 0 }, 2, 6, (c, t) => tone(1000, t)); near(y[4], 0); near(y[2], 0.7 * RMS);
});
test('bass redirection moves lows to the subwoofer', () => {
  let y = run({ bassRedir: true }, 6, 6, only(0, 40)); assert.ok(y[3] > 0.8 * RMS && y[0] < 0.1 * RMS);
  y = run({ bassRedir: true }, 6, 6, only(0, 2000)); assert.ok(y[3] < 0.01 * RMS && y[0] > 0.98 * RMS);
});
test('rear delay is applied to surrounds only', () => {
  const y = run({ rearDelay: 10, upMode: 'off' }, 6, 6, (c, t) => (t === 0 ? 0.5 : 0));
  assert.equal(y.raw[4].findIndex((v) => Math.abs(v) > 0.1), 480); assert.equal(y.raw[0].findIndex((v) => Math.abs(v) > 0.1), 0);
});
test('matrix mixer routes freely', () => {
  const m = defaults().matrix.map((r) => r.map(() => 0)); m[0][2] = 1; m[1][3] = -0.5;
  const o = { engine: 'matrix', matrix: m }; near(run(o, 6, 2, only(2))[0], RMS); near(run(o, 6, 2, only(3))[1], 0.5 * RMS); near(run(o, 6, 2, only(0))[0], 0);
});
test('limiter never exceeds the ceiling', () => {
  const l = new Limiter(SR, 1); let worst = 0;
  for (let b = 0; b < 400; b++) { const x = Float32Array.from({ length: 128 }, () => rnd() * (b % 7 ? 0.5 : 4)), o = [new Float32Array(128)]; l.process([x], o, 128); for (const v of o[0]) worst = Math.max(worst, Math.abs(v)); }
  assert.ok(worst <= 0.9771, String(worst));
});
test('imported settings are clamped', () => { const s = clean({ volume: 999, profile: 'x', upMode: 'copy', matrix: [[9]], evil: 1 }); assert.equal(s.volume, 12); assert.equal(s.profile, 'stereo'); assert.equal(s.upMode, 'copy'); assert.equal(s.matrix[0][0], 2); assert.ok(!('evil' in s)); });
test('routing falls back to what the device accepts', () => { assert.deepEqual((({ device, bus, virtual, short }) => ({ device, bus, virtual, short }))(route('s514', 8)), { device: 8, bus: 8, virtual: false, short: true }); assert.equal(route('headphones', 2).bus, 12); assert.equal(route('soundbar', 6).device, 6); assert.equal(route('soundbar', 6).short, false); assert.equal(route('soundbar', 2).short, true); assert.equal(route('s714', 12).name, '7.1.4'); assert.equal(route('s714', 10).device, 10); });
test('meter: full-scale sine reads 0 dB, rises to 99 % in 300 ms, peak falls 20 dB/s', () => {
  const m = new Meter(SR), db = (v) => 20 * Math.log10(v), feed = (secs, a) => { for (let b = 0; b < secs * SR / 128; b++) m.feed([Float32Array.from({ length: 128 }, (_, k) => tone(1000, b * 128 + k, a))]); };
  feed(0.3, 1); const v = m.read(1).vu[0]; assert.ok(v * v > 0.98 && v * v < 1, `${v}`);
  feed(1, 1); assert.ok(Math.abs(db(m.read(1).vu[0])) < 0.05); assert.ok(Math.abs(db(m.read(1).peak[0])) < 0.05);
  feed(1, 0); assert.ok(Math.abs(db(m.read(1).peak[0]) + 20) < 0.2); assert.equal(m.read(1).peak.length, 1);
});

// --- 0.5.0 ---------------------------------------------------------------------------------------
const { Loudness, Leveler, OutStage, lufs, LAYOUT } = require('../lib/worklet.js');
const { PROFILES } = globalThis.SweetSpot;
const rms = (a, from = 0) => { let s = 0; for (let i = from; i < a.length; i++) s += a[i] * a[i]; return Math.sqrt(s / (a.length - from)); };
const dB = (v) => 20 * Math.log10(v);
// Runs a whole 5.1 stream through a profile that has fewer real speakers.
const part = (profile, over, inN, gen, secs = 0.6) => {
  const r = route(profile, 8), e = new MixEngine(SR, { ...defaults(), ...over }, r.bus, 0, r.speakers), T = Math.floor(secs * SR / 128), out = Array.from({ length: r.device }, () => new Float32Array(T * 128));
  for (let b = 0; b < T; b++) { const i = Array.from({ length: inN }, (_, c) => Float32Array.from({ length: 128 }, (_, k) => gen(c, b * 128 + k))), o = out.map((x) => x.subarray(b * 128, b * 128 + 128)); e.process(i, o, 128); }
  return { out: Object.fromEntries(globalThis.SweetSpot.CHANNELS[r.device].map((n, i) => [n, out[i]])), kind: e.kind, r };
};
test('loudness: 1 kHz stereo sine at -20 dBFS reads -20 LUFS, LFE does not count', () => {
  const read = (layout, use) => { const l = new Loudness(SR, layout); let e = 0; for (let b = 0; b < 400; b++) { const x = Float32Array.from({ length: 128 }, (_, k) => 0.1 * Math.sin(2 * Math.PI * 1000 * (b * 128 + k) / SR)), v = l.block(layout.map((c) => (use.includes(c) ? x : new Float32Array(128))), 128); if (b >= 25) e += v / 375; } return lufs(e); };
  assert.ok(Math.abs(read([0, 1], [0, 1]) + 20) < 0.1, `${read([0, 1], [0, 1])}`);
  assert.ok(read(LAYOUT[6], [3]) < -100);
});
test('layouts from 2.1 to 5.0 use only the speakers that exist', () => {
  for (const p of ['s21', 's30', 's31', 's41', 's50']) for (const inN of [1, 2, 3, 5, 6]) {
    const { out, r } = part(p, {}, inN, (c, t) => 0.2 * Math.sin(2 * Math.PI * [440, 550, 660, 60, 880, 990][c] * t / SR));
    assert.equal(r.name, PROFILES[p].name);
    for (const [n, x] of Object.entries(out)) if (!r.ends.includes(n)) assert.equal(rms(x), 0, `${p} from ${inN}: ${n}`);
    assert.ok(rms(out.FL, 9600) > 0.01, `${p} from ${inN}`);
  }
});
test('2.1 to 5.0: nothing with a role gets lost', () => {
  const on = (ch) => (c, t) => (c === ch ? 0.2 * Math.sin(2 * Math.PI * 60 * t / SR) : 0), got = (p, ch, over = {}) => { const { out } = part(p, { normalize: false, ...over }, 6, on(ch)); return Object.keys(out).filter((n) => rms(out[n], 9600) > 0.01).join(); };
  assert.equal(got('s21', 2), 'FL,FR'); assert.equal(got('s21', 3), 'LFE'); assert.equal(got('s21', 4), 'FL');
  assert.equal(got('s30', 2), 'FC'); assert.equal(got('s30', 3, { downLfe: 1 }), 'FL,FR'); assert.equal(got('s30', 5), 'FR');
  assert.equal(got('s31', 3), 'LFE'); assert.equal(got('s41', 2), 'FL,FR'); assert.equal(got('s41', 4), 'SL'); assert.equal(got('s50', 4), 'SL');
  assert.equal(part('s31', {}, 6, on(0)).kind, 'downmix'); assert.equal(part('s51', {}, 6, on(0)).kind, 'pass'); assert.equal(part('s21', {}, 2, on(0)).kind, 'upmix');
});
test('stereo with ambience keeps its energy on 3.0, and 2.1 leaves the fronts alone', () => {
  let sd = 1; const rnd = () => { sd = (sd * 16807) % 2147483647; return (sd / 1073741823.5 - 1) * 0.2; }, a = Float32Array.from({ length: 48000 }, rnd), b = Float32Array.from({ length: 48000 }, rnd), gen = (c, t) => (c ? b : a)[t] || 0;
  const { out } = part('s30', {}, 2, gen, 0.9), sum = Math.hypot(rms(out.FL, 9600), rms(out.FR, 9600), rms(out.FC, 9600));
  assert.ok(Math.abs(dB(sum / Math.hypot(rms(a), rms(b)))) < 1, `${dB(sum / Math.hypot(rms(a), rms(b)))}`);
  const two = part('s21', {}, 2, gen, 0.5).out.FL; for (let i = 0; i < 2000; i++) assert.ok(Math.abs(two[i] - a[i]) < 1e-6);
});
// Programme levels in dBFS of a stereo sine, one entry per second.
const levelled = (levels, over = {}, marks = []) => {
  const e = new MixEngine(SR, { ...defaults(), levelOn: true, ...over }, 2), res = [];
  levels.forEach((l, s) => { if (marks.includes(s)) e.level.fresh(); const g = 10 ** (l / 20), y = []; for (let b = 0; b < 375; b++) { const x = Float32Array.from({ length: 128 }, (_, k) => g * Math.sin(2 * Math.PI * 1000 * (s * 48000 + b * 128 + k) / SR)), o = [new Float32Array(128), new Float32Array(128)]; e.process([x, x], o, 128); y.push(...o[0]); } res.push(dB(rms(y) * Math.SQRT2)); });
  return res;
};
test('constant volume: programmes meet at the target, boost has a limit, off means untouched', () => {
  const r = levelled([...Array(12).fill(-10), ...Array(12).fill(-25)], {}, [12]);
  assert.ok(Math.abs(r[11] + 20) < 0.5, `${r[11]}`); assert.ok(Math.abs(r[23] + 20) < 0.5, `${r[23]}`);
  assert.ok(Math.abs(levelled(Array(10).fill(-40))[9] + 34) < 0.3);
  assert.ok(levelled(Array(10).fill(-10), { levelOn: false }).every((v) => Math.abs(v + 10) < 0.01));
});
test('constant volume: a loud advert comes down fast, a short quiet scene stays quiet', () => {
  const ad = levelled([...Array(20).fill(-26), ...Array(5).fill(-8)]); assert.ok(ad[23] < -12, `${ad}`);
  const film = levelled([...Array(20).fill(-20), ...Array(6).fill(-38)]); assert.ok(film[25] < -36, `${film[25]}`);
});
test('constant volume never pushes the peaks into the limiter', () => {
  const e = new Leveler(SR); for (let b = 0; b < 375 * 20; b++) e.step(10 ** (-30 / 10), 0.9, -20, 12);
  assert.ok(e.db < 0.1, `${e.db}`);
});
const stage = (o, wetG, dryG, secs, act) => { const s = new OutStage(SR, 2, { on: true, bypass: false, calibration: {}, ...o }), y = [[], []]; for (let b = 0; b < secs * 375; b++) { if (act) act(s, b / 375); const x = Float32Array.from({ length: 128 }, (_, k) => Math.sin(2 * Math.PI * 1000 * (b * 128 + k) / SR)), w = x.map((v) => v * wetG), d = x.map((v) => v * dryG), out = [new Float32Array(128), new Float32Array(128)]; s.process([w, w], [d, d], out, 128); y[0].push(...out[0]); y[1].push(...out[1]); } return y; };
test('A/B: the plain sound plays at the loudness of the processed one, both ways', () => {
  for (const [w, d] of [[0.2, 0.05], [0.05, 0.4]]) { const y = stage({}, w, d, 4, (s, t) => { if (t === 2) s.set({ bypass: true }); })[0]; assert.ok(Math.abs(dB(rms(y.slice(48000, 90000)) / rms(y.slice(120000)))) < 0.1); }
});
test('A/B: if the match would clip, both go down together', () => {
  const y = stage({}, 1.2, 0.9, 9, (s, t) => { if (t === 2) s.set({ bypass: true }); if (t === 5) s.set({ bypass: false }); })[0], a = rms(y.slice(48000 * 3, 48000 * 4)), b = rms(y.slice(48000 * 6, 48000 * 7));
  assert.ok(Math.abs(dB(a / b)) < 0.2, `${dB(a / b)}`);
});
test('calibration: level and delay per speaker', () => {
  const y = stage({ calibration: { FL: [-6, 0], FR: [0, 10] } }, 0.2, 0, 1);
  assert.ok(Math.abs(dB(rms(y[0].slice(9600)) / rms(y[1].slice(9600))) + 6) < 0.05);
  const first = (a) => a.findIndex((v) => Math.abs(v) > 1e-3); assert.equal(first(y[1]) - first(y[0]) >= 478 && first(y[1]) - first(y[0]) <= 481, true, `${first(y[1]) - first(y[0])}`);
});
