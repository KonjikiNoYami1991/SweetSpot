// Sweet Spot DSP. Runs in the audio thread; also loadable in Node for tests.
// Independent implementation: only the documented behaviour and parameter names of
// foobar2000's channel DSPs were used as a reference, none of their code.
const FL = 0, FR = 1, FC = 2, LFE = 3, BL = 4, BR = 5, SL = 6, SR = 7, TFL = 8, TFR = 9, TBL = 10, TBR = 11;
const NAMES = ['FL', 'FR', 'FC', 'LFE', 'BL', 'BR', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'];
const NB = 12;
const H = Math.SQRT1_2;
// Channel order used by Chromium for each channel count.
const LAYOUT = {
  1: [FC], 2: [FL, FR], 3: [FL, FR, FC], 4: [FL, FR, BL, BR], 5: [FL, FR, FC, SL, SR],
  6: [FL, FR, FC, LFE, SL, SR], 8: [FL, FR, FC, LFE, BL, BR, SL, SR],
  10: [FL, FR, FC, LFE, SL, SR, TFL, TFR, TBL, TBR],
  12: [FL, FR, FC, LFE, BL, BR, SL, SR, TFL, TFR, TBL, TBR],
};
const layoutFor = (n) => LAYOUT[n] || LAYOUT[n > 12 ? 12 : n > 10 ? 10 : n > 8 ? 8 : 6];

class FFT {
  constructor(n) {
    this.n = n;
    this.cos = new Float64Array(n / 2);
    this.sin = new Float64Array(n / 2);
    for (let i = 0; i < n / 2; i++) { this.cos[i] = Math.cos(2 * Math.PI * i / n); this.sin[i] = Math.sin(2 * Math.PI * i / n); }
    this.rev = new Uint32Array(n);
    const bits = Math.log2(n);
    for (let i = 0; i < n; i++) { let r = 0; for (let b = 0; b < bits; b++) if (i & (1 << b)) r |= 1 << (bits - 1 - b); this.rev[i] = r; }
  }
  // dir = -1 forward, +1 inverse (unscaled)
  run(re, im, dir) {
    const { n, cos, sin, rev } = this;
    for (let i = 0; i < n; i++) {
      const j = rev[i];
      if (j > i) { let t = re[i]; re[i] = re[j]; re[j] = t; t = im[i]; im[i] = im[j]; im[j] = t; }
    }
    for (let size = 2; size <= n; size <<= 1) {
      const half = size >> 1, step = n / size;
      for (let s = 0; s < n; s += size) {
        for (let k = 0, w = 0; k < half; k++, w += step) {
          const a = s + k, b = a + half, c = cos[w], d = dir * sin[w];
          const xr = re[b] * c - im[b] * d, xi = re[b] * d + im[b] * c;
          re[b] = re[a] - xr; im[b] = im[a] - xi; re[a] += xr; im[a] += xi;
        }
      }
    }
  }
}

// Frequency-domain stereo decoder. Each bin gets a position in a square field
// (x: left..right, y: rear..front) from level balance and inter-channel coherence.
class SoundField {
  constructor(sampleRate) {
    this.sr = sampleRate;
    this.N = sampleRate > 50000 ? 4096 : 2048;
    this.hop = this.N / 4;
    const N = this.N, half = N / 2 + 1;
    this.fft = new FFT(N);
    this.win = new Float64Array(N);
    for (let i = 0; i < N; i++) this.win[i] = Math.sqrt(0.5 - 0.5 * Math.cos(2 * Math.PI * i / N));
    this.re = new Float64Array(N); this.im = new Float64Array(N);
    this.inL = new Float64Array(N); this.inR = new Float64Array(N);
    this.ola = Array.from({ length: NB }, () => new Float64Array(N));
    this.sr_ = Array.from({ length: NB }, () => new Float64Array(half));
    this.si_ = Array.from({ length: NB }, () => new Float64Array(half));
    this.pl = new Float64Array(half); this.pr = new Float64Array(half); this.pc = new Float64Array(half);
    this.smooth = Math.exp(-this.hop / (sampleRate * 0.03));
    this.fill = 0;
    this.gain = new Float64Array(NB);
  }
  reset() {
    this.inL.fill(0); this.inR.fill(0); this.pl.fill(0); this.pr.fill(0); this.pc.fill(0);
    for (const o of this.ola) o.fill(0);
    this.fill = 0;
  }
  // Adds decoded audio into bus[ch][0..n). n must divide the hop size.
  process(L, R, bus, n, channels, p) {
    const { N, hop } = this;
    const at = N - hop + this.fill;
    for (let i = 0; i < n; i++) { this.inL[at + i] = L[i]; this.inR[at + i] = R[i]; }
    for (const ch of channels) {
      const o = this.ola[ch], b = bus[ch];
      for (let i = 0; i < n; i++) b[i] = o[this.fill + i];
    }
    this.fill += n;
    if (this.fill >= hop) { this.fill = 0; this.block(channels, p); }
  }
  block(channels, p) {
    const { N, hop, re, im, win, sr_, si_ } = this;
    for (let i = 0; i < N; i++) { re[i] = this.inL[i] * win[i]; im[i] = this.inR[i] * win[i]; }
    this.inL.copyWithin(0, hop); this.inR.copyWithin(0, hop);
    this.fft.run(re, im, -1);
    const has = this.has || (this.has = new Uint8Array(NB));
    has.fill(0);
    for (const c of channels) has[c] = 1;
    const wrap = p.fsWrap / 2, a = this.smooth, g = this.gain;
    for (let k = 0; k <= N / 2; k++) {
      const j = k ? N - k : 0;
      const lr = 0.5 * (re[k] + re[j]), li = 0.5 * (im[k] - im[j]);
      const rr = 0.5 * (im[k] + im[j]), ri = 0.5 * (re[j] - re[k]);
      const el = lr * lr + li * li, er = rr * rr + ri * ri;
      const pl = this.pl[k] = a * this.pl[k] + (1 - a) * el;
      const pr = this.pr[k] = a * this.pr[k] + (1 - a) * er;
      const pc = this.pc[k] = a * this.pc[k] + (1 - a) * (lr * rr + li * ri);
      const al = Math.sqrt(pl), ar = Math.sqrt(pr), sum = al + ar;
      let x = 0, y = 1, coh = 1;
      if (sum > 1e-12) {
        x = (ar - al) / sum;
        coh = Math.max(-1, Math.min(1, pc / (al * ar + 1e-20)));
        // A hard-panned source has no usable phase: keep it in front.
        y = 1 - (1 - coh) * (1 - Math.abs(x * x * x));
      }
      if (p.fsFocus !== 0) {
        const r = Math.max(Math.abs(x), Math.abs(y));
        if (r > 1e-9) {
          const nr = p.fsFocus > 0 ? 1 - Math.pow(1 - r, 1 + 3 * p.fsFocus) : r * (1 + 0.8 * p.fsFocus);
          x *= nr / r; y *= nr / r;
        }
      }
      if (p.fsWrap !== 90) {
        const r = Math.max(Math.abs(x), Math.abs(y));
        const deg = Math.atan2(x, y) * 180 / Math.PI, m = Math.abs(deg);
        const t = (m <= 45 ? m / 45 * wrap : wrap + (m - 45) / 135 * (180 - wrap)) * Math.PI / 180;
        const sx = Math.sin(t) * (deg < 0 ? -1 : 1), sy = Math.cos(t);
        const e = r / Math.max(Math.abs(sx), Math.abs(sy));
        x = sx * e; y = sy * e;
      }
      y = 1 - (1 - y - p.fsShift) * p.fsDepth;
      y = y > 1 ? 1 : y < -1 ? -1 : y;

      g.fill(0);
      let gf, gs = 0, gb = 0;
      const both = has[SL] && has[BL];
      if (!has[SL] && !has[BL]) gf = 1; // 3.0 and 3.1: only the centre to find
      else if (both) {
        if (y >= 0) { gf = Math.sin(y * Math.PI / 2); gs = Math.cos(y * Math.PI / 2); }
        else { gf = 0; gs = Math.cos(-y * Math.PI / 2); gb = Math.sin(-y * Math.PI / 2); }
      } else {
        const t = (y + 1) * Math.PI / 4;
        gf = Math.sin(t); gs = Math.cos(t);
        if (has[BL]) { gb = gs; gs = 0; }
      }
      const xf = Math.max(-1, Math.min(1, x * p.fsFrontSep)), xr = Math.max(-1, Math.min(1, x * p.fsRearSep));
      let l, r, c = 0;
      if (has[FC]) {
        const t = Math.abs(xf) * Math.PI / 2, ci = p.fsCenter;
        const cg = Math.cos(t), sg = Math.sin(t);
        c = cg * ci;
        const spill = cg * Math.sqrt(1 - ci * ci) * H;
        l = spill + (xf < 0 ? sg : 0); r = spill + (xf > 0 ? sg : 0);
      } else { const t = (xf + 1) * Math.PI / 4; l = Math.cos(t); r = Math.sin(t); }
      const tr = (xr + 1) * Math.PI / 4, rl = Math.cos(tr), rrg = Math.sin(tr);
      g[FL] = gf * l; g[FR] = gf * r; g[FC] = gf * c;
      g[SL] = gs * rl * p.upRear; g[SR] = gs * rrg * p.upRear;
      g[BL] = gb * rl * p.upRear; g[BR] = gb * rrg * p.upRear;
      if (has[TFL]) {
        const d = p.upHeight * Math.sqrt(Math.max(0, 1 - Math.abs(coh))) * 0.5;
        g[TFL] = g[TBL] = d * rl; g[TFR] = g[TBR] = d * rrg;
      }

      // Unit phasors; total magnitude keeps the bin's energy.
      const ml = Math.sqrt(el) + 1e-20, mr = Math.sqrt(er) + 1e-20, mag = Math.sqrt(el + er);
      const ulr = lr / ml * mag, uli = li / ml * mag, urr = rr / mr * mag, uri = ri / mr * mag;
      let cr = lr + rr, ci2 = li + ri; const mc = Math.sqrt(cr * cr + ci2 * ci2) + 1e-20;
      cr *= mag / mc; ci2 *= mag / mc;
      for (const ch of channels) {
        if (ch === LFE) continue;
        const q = g[ch];
        if (ch === FC) { sr_[ch][k] = q * cr; si_[ch][k] = q * ci2; }
        else if (ch & 1) { sr_[ch][k] = q * urr; si_[ch][k] = q * uri; }
        else { sr_[ch][k] = q * ulr; si_[ch][k] = q * uli; }
      }
    }
    const list = channels.filter((c) => c !== LFE);
    for (let q = 0; q < list.length; q += 2) this.inverse(list[q], list[q + 1]);
  }
  inverse(a, b) {
    const { N, hop, re, im, win } = this;
    const ar = this.sr_[a], ai = this.si_[a];
    const br = b === undefined ? null : this.sr_[b], bi = b === undefined ? null : this.si_[b];
    for (let k = 0; k <= N / 2; k++) {
      const edge = k === 0 || k === N / 2;
      const xr = ar[k], xi = edge ? 0 : ai[k], yr = br ? br[k] : 0, yi = br && !edge ? bi[k] : 0;
      re[k] = xr - yi; im[k] = xi + yr;
      if (!edge) { re[N - k] = xr + yi; im[N - k] = yr - xi; }
    }
    this.fft.run(re, im, 1);
    const s = 0.5 / N; // sqrt-Hann twice at 75 % overlap sums to 2
    for (const [ch, buf] of [[a, re], [b, im]]) {
      if (ch === undefined) continue;
      const o = this.ola[ch];
      o.copyWithin(0, hop); o.fill(0, N - hop);
      for (let i = 0; i < N; i++) o[i] += buf[i] * win[i] * s;
    }
  }
}

class Biquad {
  constructor() { this.x1 = this.x2 = this.y1 = this.y2 = 0; this.b0 = 1; this.b1 = this.b2 = this.a1 = this.a2 = 0; }
  set(type, f, sr) {
    const w = 2 * Math.PI * f / sr, c = Math.cos(w), al = Math.sin(w) * H, a0 = 1 + al;
    const k = type === 'lp' ? 1 - c : 1 + c;
    this.b0 = this.b2 = k / 2 / a0; this.b1 = (type === 'lp' ? k : -k) / a0;
    this.a1 = -2 * c / a0; this.a2 = (1 - al) / a0;
  }
  run(x) {
    const y = this.b0 * x + this.b1 * this.x1 + this.b2 * this.x2 - this.a1 * this.y1 - this.a2 * this.y2;
    this.x2 = this.x1; this.x1 = x; this.y2 = this.y1; this.y1 = Math.abs(y) < 1e-25 ? 0 : y;
    return y;
  }
}
class LR4 {
  constructor() { this.a = new Biquad(); this.b = new Biquad(); }
  set(t, f, sr) { this.a.set(t, f, sr); this.b.set(t, f, sr); }
  run(x) { return this.b.run(this.a.run(x)); }
}

const OTHER = { [BL]: SL, [BR]: SR, [SL]: BL, [SR]: BR };
// No speaker for this channel, not even the other pair of surrounds standing free.
const lost = (c, src, dst) => !dst.includes(c) && !(c in OTHER && dst.includes(OTHER[c]) && !src.includes(OTHER[c]));
// bus (12) -> target speakers coefficients
function fitMatrix(srcN, dst, p, spread) {
  const src = layoutFor(srcN);
  const m = Array.from({ length: NB }, () => new Float64Array(NB));
  const inDst = (c) => dst.includes(c), inSrc = (c) => src.includes(c);
  const add = (o, i, g) => { m[o][i] += g; };
  if (srcN === 1) { // mono arrives on FC; feed both fronts unless a centre exists
    if (inDst(FC)) add(FC, FC, 1); else { add(FL, FC, 1); add(FR, FC, 1); }
  } else {
    const folds = src.some((c) => lost(c, src, dst));
    const rs = p.downInvert ? -1 : 1;
    for (const c of src) {
      if (inDst(c)) { add(c, c, folds && (c === FL || c === FR) ? p.downFront : 1); continue; }
      const right = c & 1, front = right ? FR : FL;
      if (c === FC) { add(FL, FC, p.downCenter); add(FR, FC, p.downCenter); }
      else if (c === LFE) { add(FL, LFE, p.downLfe); add(FR, LFE, p.downLfe); }
      else if (c === FL || c === FR) add(FC, c, 0.5);
      else if (c === BL || c === BR || c === SL || c === SR) {
        const alt = c === BL ? SL : c === BR ? SR : c === SL ? BL : BR;
        if (inDst(alt)) add(alt, c, inSrc(alt) ? H : 1); else add(front, c, rs * p.downRear);
      } else {
        const sur = right ? SR : SL, back = right ? BR : BL;
        const to = c <= TFR ? front : inDst(sur) ? sur : inDst(back) ? back : front;
        add(to, c, H * (to === front ? p.downRear : 1));
      }
    }
    if (dst.length === 1) for (let i = 0; i < NB; i++) { m[FC][i] = i === FC ? p.downCenter : 0.5 * (m[FL][i] + m[FR][i]); }
    // Multichannel source on a bigger layout: spread the surrounds to the speakers it does not feed.
    if (spread && srcN >= 4) {
      if (inSrc(SL) && !inSrc(BL) && inDst(BL)) { m[SL][SL] = m[BL][SL] = H; m[SR][SR] = m[BR][SR] = H; }
      if (inDst(TFL) && !inSrc(TFL)) {
        const s = inSrc(SL) ? SL : BL, g = p.upHeight * 0.5;
        add(TFL, FL, g); add(TFR, FR, g); add(TBL, s, g); add(TBR, s + 1, g);
      }
    }
  }
  return m;
}
function normalizeRows(m, src) {
  let top = 1;
  for (const row of m) { let s = 0; for (const c of src) s += Math.abs(row[c]); if (s > top) top = s; }
  if (top > 1) for (const row of m) for (let i = 0; i < row.length; i++) row[i] /= top;
  return top;
}

// Loudness of one block as in ITU-R BS.1770: K-weighting, surrounds +1.5 dB, no LFE.
class Loudness {
  constructor(sampleRate, layout) {
    const pre = () => {
      const f = new Biquad(), K = Math.tan(Math.PI * 1681.974450955533 / sampleRate), Q = 0.7071752369554196, V = Math.pow(10, 3.999843853973347 / 20), B = Math.pow(V, 0.4996667741545416), a0 = 1 + K / Q + K * K;
      f.b0 = (V + B * K / Q + K * K) / a0; f.b1 = 2 * (K * K - V) / a0; f.b2 = (V - B * K / Q + K * K) / a0;
      f.a1 = 2 * (K * K - 1) / a0; f.a2 = (1 - K / Q + K * K) / a0;
      return f;
    };
    const low = () => {
      const f = new Biquad(), K = Math.tan(Math.PI * 38.13547087602444 / sampleRate), Q = 0.5003270373238773, a0 = 1 + K / Q + K * K;
      f.b0 = 1; f.b1 = -2; f.b2 = 1; f.a1 = 2 * (K * K - 1) / a0; f.a2 = (1 - K / Q + K * K) / a0;
      return f;
    };
    this.ch = layout.map((c) => (c === LFE ? null : { w: c >= BL && c <= SR ? 1.41 : 1, a: pre(), b: low() }));
  }
  // `chans` in layout order. Returns the weighted mean square.
  block(chans, n) {
    let e = 0;
    for (let i = 0; i < this.ch.length; i++) {
      const f = this.ch[i], x = chans[i];
      if (!f || !x) continue;
      let s = 0;
      for (let k = 0; k < n; k++) { const v = f.b.run(f.a.run(x[k])); s += v * v; }
      e += f.w * s / n;
    }
    return e;
  }
}
const lufs = (e) => -0.691 + 10 * Math.log10(e + 1e-12);

// Slow gain that brings programmes to the same loudness. Quiet scenes inside a programme are left
// quiet; a sudden jump, such as an advert, is pulled down fast. Boosts stop before the peaks clip,
// so the limiter has nothing extra to do.
class Leveler {
  constructor(sampleRate) { this.dt = 128 / sampleRate; this.db = 0; this.fresh(); }
  fresh() { this.age = 0; this.slow = 0; this.fast = 0; this.under = 0; this.peak = 0; }
  step(e, peak, target, max) {
    const dt = this.dt;
    this.peak = Math.max(peak, this.peak * Math.pow(10, -dt / 20 * 1.5)); // 1.5 dB/s
    if (lufs(e) < -60) return this.db; // silence says nothing about the programme
    this.fast += (e - this.fast) * Math.max(dt / 0.8, dt / (this.age + dt));
    this.under = lufs(this.fast) < lufs(this.slow) - 10 ? this.under + dt : 0;
    if (this.under === 0 || this.under > 8) this.slow += (e - this.slow) * Math.max(dt / 15, dt / (this.age + dt));
    this.age += dt;
    let want = target - Math.max(lufs(this.slow), lufs(this.fast) - 6);
    want = Math.max(-18, Math.min(max, want));
    if (want > 0) want = Math.min(want, Math.max(0, -1 - 20 * Math.log10(this.peak + 1e-9)));
    if (this.age < 0.4 && want > this.db) return this.db;
    const up = (this.age < 4 ? 6 : 1.5) * dt, down = 10 * dt;
    this.db += Math.max(-down, Math.min(up, want - this.db));
    return this.db;
  }
}

// The untouched programme, for comparison: a plain standard downmix, or the source as it is.
const PLAIN = { downFront: 1, downCenter: H, downRear: H, downLfe: 0, downInvert: false, upHeight: 0 };

class MixEngine {
  constructor(sampleRate, params, outN, plainN = 0, speakers = null) {
    this.sr = sampleRate; this.srcN = 0; this.plainN = plainN;
    this.map = layoutFor(outN); this.dst = speakers ? this.map.filter((c) => speakers.includes(NAMES[c])) : this.map;
    this.front = !this.dst.some((c) => c === FC || c in OTHER); // nothing to spread to but a subwoofer
    this.loud = new Loudness(sampleRate, this.dst); this.level = new Leveler(sampleRate); this.lev = 1;
    this.held = Array.from({ length: plainN }, () => new Float32Array(8192)); this.heldAt = 0;
    this.mk = () => Array.from({ length: NB }, () => new Float64Array(128));
    this.src = this.mk(); this.bus = this.mk(); this.fit = this.mk();
    this.field = new SoundField(sampleRate);
    this.lp = Array.from({ length: NB }, () => new LR4()); this.hp = Array.from({ length: NB }, () => new LR4());
    this.dly = Array.from({ length: NB }, () => new Float32Array(16384)); this.dp = 0;
    this.cur = null; this.vol = null;
    this.set(params);
  }
  set(p) {
    this.p = p;
    for (const f of this.lp) f.set('lp', p.bassFreq, this.sr);
    for (const f of this.hp) f.set('hp', p.bassFreq, this.sr);
    this.plan();
  }
  plan() {
    const p = this.p, n = this.srcN || 2, dst = this.dst;
    this.upmix = p.engine === 'mixer' && n <= 2 && dst.length > 2 && p.upMode !== 'off';
    let m;
    if (p.engine === 'matrix') {
      m = Array.from({ length: NB }, (_, o) => { const r = new Float64Array(NB); if (dst.includes(o)) for (let i = 0; i < 8; i++) r[i] = p.matrix[o][i]; return r; });
      if (p.matrixNormalize) normalizeRows(m, layoutFor(n === 1 ? 2 : n));
    } else if (this.upmix) m = Array.from({ length: NB }, (_, o) => { const r = new Float64Array(NB); r[o] = 1; return r; });
    else {
      m = fitMatrix(n, dst, p, p.upMode !== 'off');
      if (p.normalize) normalizeRows(m, layoutFor(n));
    }
    this.goal = m;
    if (this.plainN) {
      const q = fitMatrix(n, this.plainN === this.map.length ? dst : layoutFor(this.plainN), PLAIN, false);
      if (n === 1) { for (const r of q) r.fill(0); q[FL][FC] = q[FR][FC] = 1; }
      this.plain = q;
    }
    this.lag = this.upmix && p.upMode === 'freesurround' && !this.front ? this.field.N : 0;
    if (!this.cur) this.cur = m.map((r) => Float64Array.from(r));
    this.kind = this.upmix || (p.engine === 'mixer' && p.upMode !== 'off' && n >= 4 && dst.length > n && dst.length >= 8) ? 'upmix' : p.engine === 'matrix' ? 'matrix'
      : n > 1 && layoutFor(n).some((c) => lost(c, layoutFor(n), dst)) ? 'downmix' : 'pass';
  }
  process(input, output, n, plain) {
    const cnt = input.length;
    if (cnt && cnt !== this.srcN) { this.srcN = cnt; this.field.reset(); this.cur = null; this.plan(); }
    const p = this.p, src = this.src, dst = this.dst;
    for (const b of src) b.fill(0);
    if (cnt) {
      const map = layoutFor(cnt);
      for (let i = 0; i < Math.min(cnt, map.length); i++) src[map[i]].set(input[i]);
      if (cnt === 1 && (p.engine === 'matrix' || this.upmix)) { src[FL].set(input[0]); src[FR].set(input[0]); src[FC].fill(0); }
    }
    if (plain && plain.length) this.dry(src, plain, n);
    let mixIn = src;
    if (this.upmix) { mixIn = this.bus; for (const b of mixIn) b.fill(0); this.expand(src, mixIn, n, dst); }

    const out = this.fit;
    for (const o of dst) {
      const b = out[o]; b.fill(0);
      const cur = this.cur[o], goal = this.goal[o];
      for (let i = 0; i < NB; i++) {
        const a = cur[i], z = a + (goal[i] - a) * 0.2;
        cur[i] = Math.abs(goal[i] - z) < 1e-6 ? goal[i] : z;
        if (a === 0 && z === 0) continue;
        const s = mixIn[i], d = (z - a) / n;
        for (let k = 0; k < n; k++) b[k] += s[k] * (a + d * k);
      }
    }
    if (p.engine === 'mixer') {
      this.width(out, n);
      if (dst.includes(LFE)) this.sub(out, src, n, dst);
      this.delay(out, n, dst);
    }
    if (p.levelOn) this.even(out, n, dst);
    else if (this.lev !== 1) { this.level.db = 0; this.level.fresh(); this.ramp(out, n, dst, 1); }
    const v = Math.pow(10, p.volume / 20), v0 = this.vol === null ? v : this.vol;
    this.vol = v0 + (v - v0) * 0.2;
    for (let c = 0; c < output.length; c++) {
      const b = out[this.map[c]], o = output[c];
      if (!dst.includes(this.map[c])) { o.fill(0); continue; }
      const d = (this.vol - v0) / n;
      for (let k = 0; k < n; k++) o[k] = b[k] * (v0 + d * k);
    }
  }
  // Same delay as the processed sound, so switching between the two does not skip.
  dry(src, plain, n) {
    const map = layoutFor(plain.length);
    for (let c = 0; c < plain.length; c++) {
      const q = this.held[c], row = this.plain[map[c]], o = plain[c];
      for (let k = 0; k < n; k++) {
        let x = 0;
        for (let i = 0; i < NB; i++) if (row[i]) x += row[i] * src[i][k];
        q[(this.heldAt + k) & 8191] = x;
        o[k] = q[(this.heldAt + k - this.lag) & 8191];
      }
    }
    this.heldAt = (this.heldAt + n) & 8191;
  }
  even(out, n, dst) {
    let peak = 0;
    const list = dst.map((c) => out[c]);
    for (const b of list) for (let k = 0; k < n; k++) { const a = Math.abs(b[k]); if (a > peak) peak = a; }
    const db = this.level.step(this.loud.block(list, n), peak, this.p.levelTarget, this.p.levelMax);
    this.ramp(out, n, dst, Math.pow(10, db / 20));
  }
  ramp(out, n, dst, goal) {
    const a = this.lev, z = Math.abs(goal - a) < 1e-5 ? goal : a + (goal - a) * 0.2, d = (z - a) / n;
    this.lev = z;
    for (const c of dst) { const b = out[c]; for (let k = 0; k < n; k++) b[k] *= a + d * k; }
  }
  expand(src, bus, n, dst) {
    const p = this.p, L = src[FL], R = src[FR], has = (c) => dst.includes(c);
    if (this.front) { bus[FL].set(L); bus[FR].set(R); return; }
    if (p.upMode === 'freesurround') { this.field.process(L, R, bus, n, dst, p); return; }
    const inv = p.upInvert ? -1 : 1, split = has(SL) && has(BL) ? H : 1;
    for (let k = 0; k < n; k++) {
      const l = L[k], r = R[k], mid = (l + r) * 0.5;
      let rl, rr;
      if (p.upMode === 'copy') { rl = l; rr = r; }
      else { const s = (l - r) * 0.5; rl = s + p.frontInRear * l; rr = -s + p.frontInRear * r; }
      rl *= p.upRear; rr *= p.upRear * inv;
      bus[FL][k] = l + p.rearInFront * rl; bus[FR][k] = r + p.rearInFront * rr;
      if (has(FC)) bus[FC][k] = mid * p.upCenter;
      if (has(SL)) { bus[SL][k] = rl * split; bus[SR][k] = rr * split; }
      if (has(BL)) { bus[BL][k] = rl * split; bus[BR][k] = rr * split; }
      if (has(TFL)) { const h = p.upHeight * 0.5; bus[TFL][k] = bus[TBL][k] = rl * h; bus[TFR][k] = bus[TBR][k] = rr * h; }
    }
  }
  width(out, n) {
    const w = this.p.width; if (w === 1) return;
    const l = out[FL], r = out[FR];
    for (let k = 0; k < n; k++) { const m = (l[k] + r[k]) * 0.5, s = (l[k] - r[k]) * 0.5 * w; l[k] = m + s; r[k] = m - s; }
  }
  sub(out, src, n, dst) {
    const p = this.p, lfe = out[LFE];
    if (!p.useSub) {
      for (let k = 0; k < n; k++) { const x = lfe[k] * p.downLfe; out[FL][k] += x; out[FR][k] += x; lfe[k] = 0; }
      return;
    }
    for (let k = 0; k < n; k++) lfe[k] *= p.subVolume;
    if (p.bassRedir) {
      for (const c of dst) {
        if (c === LFE) continue;
        const b = out[c], lp = this.lp[c], hp = this.hp[c];
        for (let k = 0; k < n; k++) { const x = b[k]; lfe[k] += lp.run(x) * p.subVolume; const y = hp.run(x); if (!p.satIntact) b[k] = y; }
      }
    } else if (this.upmix && p.subUpVolume > 0) {
      const lp = this.lp[LFE], L = src[FL], R = src[FR];
      for (let k = 0; k < n; k++) lfe[k] += lp.run((L[k] + R[k]) * H) * p.subUpVolume;
    }
  }
  delay(out, n, dst) {
    const d = Math.round(this.p.rearDelay * this.sr / 1000), mask = 16383;
    for (const c of [BL, BR, SL, SR]) {
      if (!dst.includes(c)) continue;
      const q = this.dly[c], b = out[c];
      for (let k = 0; k < n; k++) { const w = (this.dp + k) & mask; q[w] = b[k]; b[k] = q[(w - d) & mask]; }
    }
    this.dp = (this.dp + n) & mask;
  }
}

// Linked peak limiter, one block of look-ahead, never exceeds the ceiling.
class Limiter {
  constructor(sampleRate, channels) {
    this.ceil = 0.977; this.on = true;
    this.prev = Array.from({ length: channels }, () => new Float32Array(128));
    this.need = 1; this.edge = 1; this.rise = Math.pow(10, 0.05 * 128 / sampleRate / 0.01); // 1 dB per 10 ms
  }
  process(input, output, n) {
    let peak = 0;
    for (const c of input) for (let i = 0; i < n; i++) { const a = Math.abs(c[i]); if (a > peak) peak = a; }
    const need = this.on && peak > this.ceil ? this.ceil / peak : 1;
    const end = Math.min(this.need, need, this.edge * this.rise), d = (end - this.edge) / n;
    for (let c = 0; c < output.length; c++) {
      const p = this.prev[c], o = output[c], x = input[c];
      for (let i = 0; i < n; i++) o[i] = p[i] * (this.edge + d * i);
      if (x) p.set(x); else p.fill(0);
    }
    this.need = need; this.edge = end;
    return end;
  }
}

// Last stage before the speakers: comparison with the plain sound at equal loudness, then speaker
// calibration, then the limiter.
class OutStage {
  constructor(sampleRate, channels, o) {
    this.sr = sampleRate; this.map = layoutFor(channels); this.n = channels;
    this.lim = new Limiter(sampleRate, channels);
    this.lw = new Loudness(sampleRate, this.map); this.ld = new Loudness(sampleRate, this.map);
    this.ew = this.ed = 0; this.age = 0; this.peak = 0; this.bypass = false; this.b = 0; this.share = 1; this.hold = 0;
    this.buf = Array.from({ length: channels }, () => new Float32Array(128));
    this.line = Array.from({ length: channels }, () => new Float32Array(16384)); this.at = 0;
    this.gain = new Float64Array(channels).fill(1); this.late = new Float64Array(channels); this.first = true;
    this.set(o);
  }
  set(o) {
    if ('on' in o) this.lim.on = o.on;
    if ('bypass' in o && o.bypass !== this.bypass) { this.bypass = o.bypass; this.hold = 30; }
    if (o.calibration) {
      const get = (c, i) => { const v = o.calibration[NAMES[c]]; return v ? v[i] : 0; };
      this.goalG = this.map.map((c) => Math.pow(10, get(c, 0) / 20));
      this.goalD = this.map.map((c) => Math.round(get(c, 1) * this.sr / 1000));
      if (this.first) { this.gain.set(this.goalG); this.late.set(this.goalD); this.first = false; }
    }
  }
  // Gain that makes the plain sound as loud as the processed one.
  match() { return this.ed > 1e-10 && this.ew > 1e-10 ? Math.min(16, Math.max(1 / 16, Math.sqrt(this.ew / this.ed))) : 1; }
  process(wet, dry, output, n) {
    const dt = n / this.sr;
    const w = this.lw.block(wet, n), d = this.ld.block(dry, n);
    if (lufs(d) > -60 && lufs(w) > -70) {
      const a = Math.max(dt / 4, dt / (this.age + dt));
      this.ew += (w - this.ew) * a; this.ed += (d - this.ed) * a; this.age += dt;
    }
    let peak = 0;
    for (const c of dry) for (let i = 0; i < n; i++) { const v = Math.abs(c[i]); if (v > peak) peak = v; }
    this.peak = Math.max(peak, this.peak * Math.pow(10, -dt / 20));
    const m = this.match();
    // If the plain sound would clip at that gain, lower both while the listener is comparing.
    this.hold = this.bypass ? 30 : Math.max(0, this.hold - dt);
    const goal = this.hold > 0 ? Math.min(1, this.lim.ceil / (this.peak * m + 1e-9)) : 1;
    const s0 = this.share, s1 = this.share = goal < s0 ? s0 + (goal - s0) * 0.3 : Math.min(goal, s0 * Math.pow(10, dt / 20));
    const b0 = this.b, step = n / (this.sr * 0.03), b1 = this.b = this.bypass ? Math.min(1, b0 + step) : Math.max(0, b0 - step);
    const m0 = this.m === undefined ? m : this.m; this.m = m;
    for (let c = 0; c < this.n; c++) {
      const x = wet[c], y = dry[c], z = this.buf[c], q = this.line[c], g0 = this.gain[c], g1 = this.gain[c] = g0 + (this.goalG[c] - g0) * 0.2;
      let late = this.late[c]; const to = this.goalD[c];
      for (let i = 0; i < n; i++) {
        const t = i / n, b = b0 + (b1 - b0) * t, s = s0 + (s1 - s0) * t;
        q[(this.at + i) & 16383] = s * ((x ? x[i] * (1 - b) : 0) + (y && b ? y[i] * b * (m0 + (m - m0) * t) : 0));
        if (late !== to) { const e = to - late; late = Math.abs(e) < 0.05 ? to : late + Math.sign(e) * 0.05; }
        const f = Math.floor(late), r = late - f, p = this.at + i - f;
        z[i] = (r ? q[p & 16383] * (1 - r) + q[(p - 1) & 16383] * r : q[p & 16383]) * (g0 + (g1 - g0) * t);
      }
      this.late[c] = late;
    }
    this.at = (this.at + n) & 16383;
    return this.lim.process(this.buf, output, n);
  }
}
// Per-channel meter. `vu`: RMS with VU ballistics (99 % of a step in 300 ms), scaled so a full-scale
// sine reads 0 dBFS. `peak`: instant attack, 20 dB/s release. Values are linear.
class Meter {
  constructor(sampleRate) {
    this.a = 1 - Math.exp(-128 / (sampleRate * 0.3 / Math.log(100)));
    this.fall = Math.pow(10, -128 / sampleRate);
    this.ms = new Float64Array(NB); this.peak = new Float64Array(NB);
  }
  feed(chans) {
    for (let c = 0; c < NB; c++) {
      const x = chans[c]; let s = 0, m = 0;
      if (x) for (let i = 0; i < x.length; i++) { const v = x[i]; s += v * v; if (v > m) m = v; else if (-v > m) m = -v; }
      this.ms[c] += this.a * (s / 128 - this.ms[c]);
      this.peak[c] = Math.max(m, this.peak[c] * this.fall);
    }
  }
  read(n) { return { vu: Array.from(this.ms.subarray(0, n), (v) => Math.sqrt(2 * v)), peak: Array.from(this.peak.subarray(0, n)) }; }
}

if (typeof registerProcessor === 'function') {
  registerProcessor('sweet-spot-mixer', class extends AudioWorkletProcessor {
    constructor(o) {
      super();
      this.e = new MixEngine(sampleRate, o.processorOptions.params, o.outputChannelCount[0], o.outputChannelCount[1], o.processorOptions.speakers);
      this.shown = this.e.dst.map((c) => this.e.map.indexOf(c));
      this.mi = new Meter(sampleRate); this.mo = new Meter(sampleRate); this.t = 0; this.live = true;
      this.port.onmessage = ({ data }) => { if (data.params) this.e.set(data.params); if (data.fresh) this.e.level.fresh(); if (data.stop) this.live = false; };
    }
    process([i], [o, plain]) {
      this.e.process(i, o, 128, plain);
      this.mi.feed(i); this.mo.feed(this.shown.map((c) => o[c]));
      if (++this.t >= 12) {
        this.t = 0;
        this.port.postMessage({ srcN: this.e.srcN, kind: this.e.kind, input: this.mi.read(this.e.srcN), output: this.mo.read(this.shown.length), level: this.e.p.levelOn ? this.e.level.db : null });
      }
      return this.live;
    }
  });
  registerProcessor('sweet-spot-limiter', class extends AudioWorkletProcessor {
    constructor(o) { super(); this.l = new OutStage(sampleRate, o.outputChannelCount[0], o.processorOptions); this.live = true; this.port.onmessage = ({ data }) => { this.l.set(data); if (data.stop) this.live = false; }; }
    process([wet, dry], [o]) { this.l.process(wet, dry, o, 128); return this.live; }
  });
} else if (typeof module !== 'undefined') module.exports = { Meter, MixEngine, SoundField, Limiter, Loudness, Leveler, OutStage, lufs, FFT, fitMatrix, LAYOUT };
