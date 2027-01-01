// Runs the extension's engine on random settings and prints what comes out, for parity.rs.
const path = require('node:path'), root = path.join(__dirname, '../../..');
require(path.join(root, 'lib/defaults.js'));
const { MixEngine, OutStage } = require(path.join(root, 'lib/worklet.js'));
const { FIELDS, defaults, clean, route, PROFILES, CHANNELS } = globalThis.SweetSpot;
let seed = 12345;
const rnd = () => { seed = (seed * 48271) % 2147483647; return seed / 2147483647; };
const T = 60, IN = [1, 2, 2, 3, 4, 5, 6, 6, 8, 10, 12], keys = Object.keys(PROFILES).filter((p) => !PROFILES[p].virtual);
const cases = [];
for (let n = 0; n < 160; n++) {
  const s = defaults();
  for (const [k, [def, a, b]] of Object.entries(FIELDS)) {
    if (rnd() < 0.35) continue;
    if (typeof def === 'boolean') s[k] = rnd() < 0.5; else if (Array.isArray(a)) s[k] = a[Math.floor(rnd() * a.length)]; else s[k] = a + rnd() * (b - a);
  }
  s.syncDelay *= 0.2; // the cases are short
  if (rnd() < 0.8) s.engine = 'mixer';
  s.matrix = s.matrix.map((r) => r.map((v) => (rnd() < 0.3 ? rnd() * 2 - 1 : v)));
  s.profile = keys[n % keys.length];
  const p = { ...clean(s), calibration: { FL: [-3 + rnd() * 6, rnd() * 5], SL: [2, 3.3], FC: [-1, 0] } };
  const inN = IN[Math.floor(rnd() * IN.length)], thenN = IN[Math.floor(rnd() * IN.length)], max = [2, 6, 8, 10, 12][Math.floor(rnd() * 5)], r = route(p.profile, max), SR = [44100, 48000, 96000][n % 3];
  const e = new MixEngine(SR, p, r.bus, r.device, r.speakers), o = new OutStage(SR, r.device, { on: p.limiter, sync: p.syncDelay, calibration: p.calibration, bypass: false });
  const later = n % 2 ? p.syncDelay : rnd() * 120; // half of them change the delay while playing
  const input = [], output = [], f = Array.from({ length: 12 }, () => 50 + rnd() * 3000), g = Array.from({ length: 12 }, () => rnd() * 0.8);
  for (let b = 0; b < 2 * T; b++) { // the source changes half way
    const i = f.slice(0, b < T ? inN : thenN).map((q, c) => Float32Array.from({ length: 128 }, (_, k) => g[c] * Math.sin(2 * Math.PI * q * (b * 128 + k) / SR) + (rnd() - 0.5) * 0.2));
    const mk = () => Array.from({ length: r.device }, () => new Float32Array(128)), wet = mk(), dry = mk(), out = mk();
    if (b === 40) o.set({ bypass: true });
    if (b === 50) o.set({ sync: later });
    e.process(i, wet, 128, dry); o.process(wet, dry, out, 128);
    for (const c of i) input.push(...c);
    for (const c of out) output.push(...c);
  }
  cases.push({ rate: SR, max, inN, thenN, params: p, later, device: r.device, name: r.name, speakers: r.speakers.length, kind: e.kind, short: r.short, input: Buffer.from(Float32Array.from(input).buffer).toString('hex'), output: Buffer.from(Float32Array.from(output).buffer).toString('hex') });
}
process.stdout.write(JSON.stringify(cases));
