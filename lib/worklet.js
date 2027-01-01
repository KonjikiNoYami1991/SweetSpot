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

// Everything that happens in the frequency domain, in one pass: decoding a pair of channels into more
// (primary/ambient analysis from level balance and inter-channel coherence), then folding channels
// that have no speaker into those that have one without letting them cancel or pile up.
class Field {
  constructor(sampleRate) {
    this.N = sampleRate > 50000 ? 4096 : 2048;
    // Looking far back costs no delay, only looking ahead does. So the window that reads the sound is long
    // and leans to the present, and the one that writes covers just the last hundredth of a second.
    this.S = this.N / 4; this.hop = this.S / 2;
    const N = this.N, half = N / 2 + 1, mk = (n, len) => Array.from({ length: n }, () => new Float64Array(len));
    this.fft = new FFT(N);
    this.win = new Float64Array(N); this.wout = new Float64Array(this.S);
    const S = this.S, half2 = S / 2, bell = (i, n) => Math.sqrt(0.5 - 0.5 * Math.cos(2 * Math.PI * i / n));
    for (let i = 0; i < N; i++) this.win[i] = i < N - half2 ? bell(i, 2 * (N - half2)) : bell(i - N + S, S);
    // Read and written, a sound passes under a plain Hann window, and those add up to a constant.
    for (let i = 0; i < S; i++) this.wout[i] = bell(i, S) ** 2 / this.win[N - S + i];
    this.re = new Float64Array(N); this.im = new Float64Array(N);
    this.in = mk(NB, N); this.ola = mk(NB, this.S);
    this.xr = mk(NB, half); this.xi = mk(NB, half); // the source
    this.yr = mk(NB, half); this.yi = mk(NB, half); // decoded channels
    this.zr = new Float64Array(half); this.zi = new Float64Array(half); // one folded speaker
    this.pl = mk(2, half); this.pr = mk(2, half); this.pc = mk(2, half); // front pair, surround pair
    this.es = mk(4 * NB, half); this.ev = mk(4 * NB, half); this.cr = mk(4 * NB, half); this.ci = mk(4 * NB, half);
    this.smooth = Math.exp(-this.hop / (sampleRate * 0.03));
    this.slow = Math.exp(-this.hop / (sampleRate * 0.1));
    this.fill = 0;
    this.gain = new Float64Array(NB);
    // The same ambience from two pairs of speakers would collapse into a point between them. Each added
    // pair gets its own smooth all-pass: 0 to 5 ms of group delay, wandering with frequency.
    this.dr = mk(3, half); this.di = mk(3, half);
    [[0.5, 0], [0.71, 2.1], [0.93, 4.2]].forEach(([rate, at], q) => {
      let ph = 0;
      for (let k = 0; k < half; k++) {
        const erb = 21.4 * Math.log10(1 + 0.00437 * k * sampleRate / N);
        this.dr[q][k] = Math.cos(ph); this.di[q][k] = -Math.sin(ph);
        ph += 2 * Math.PI * sampleRate / N * 0.0025 * (1 + Math.sin(2 * Math.PI * rate * erb + at));
      }
    });
  }
  reset() {
    for (const list of [this.in, this.ola, this.pl, this.pr, this.pc, this.es, this.ev, this.cr, this.ci]) for (const b of list) b.fill(0);
    this.fill = 0;
  }
  // Reads the source channels from `src`, writes the channels in `t.outs` to `out`. n must divide the hop.
  process(src, out, n, t, m, p) {
    const { N, hop, fill } = this, at = N - hop + fill;
    for (const c of t.ins) this.in[c].set(src[c], at);
    for (const c of t.outs) { const o = this.ola[c], b = out[c]; for (let i = 0; i < n; i++) b[i] = o[fill + i]; }
    this.fill += n;
    if (this.fill >= hop) { this.fill = 0; this.block(t, m, p); }
  }
  block(t, m, p) {
    for (let q = 0; q < t.ins.length; q += 2) this.forward(t.ins[q], t.ins[q + 1]);
    if (t.front) this.decode(t, p);
    if (t.rear >= 0) this.divide(t, p);
    let held;
    for (const o of t.outs) {
      let r = this.yr[o], i = this.yi[o];
      if (t.folds.includes(o)) { this.fold(o, t, m[o]); r = this.zr; i = this.zi; }
      // Two real signals share one transform.
      if (held === undefined) { held = o; this.pack(r, i, true); } else { this.pack(r, i, false); this.inverse(held, o); held = undefined; }
    }
    if (held !== undefined) this.inverse(held);
  }
  forward(a, b) {
    const { N, hop, re, im, win } = this, x = this.in[a], y = b === undefined ? null : this.in[b];
    for (let i = 0; i < N; i++) { re[i] = x[i] * win[i]; im[i] = y ? y[i] * win[i] : 0; }
    x.copyWithin(0, hop); if (y) y.copyWithin(0, hop);
    this.fft.run(re, im, -1);
    for (let k = 0; k <= N / 2; k++) {
      const j = k ? N - k : 0;
      this.xr[a][k] = 0.5 * (re[k] + re[j]); this.xi[a][k] = 0.5 * (im[k] - im[j]);
      if (y) { this.xr[b][k] = 0.5 * (im[k] + im[j]); this.xi[b][k] = 0.5 * (re[j] - re[k]); }
    }
  }
  // Balance and coherence of a pair, smoothed over 30 ms.
  pair(q, k, lr, li, rr, ri, el, er) {
    const a = this.smooth;
    const pl = this.pl[q][k] = a * this.pl[q][k] + (1 - a) * el;
    const pr = this.pr[q][k] = a * this.pr[q][k] + (1 - a) * er;
    const pc = this.pc[q][k] = a * this.pc[q][k] + (1 - a) * (lr * rr + li * ri);
    const al = Math.sqrt(pl), ar = Math.sqrt(pr), sum = al + ar;
    this.x = 0; this.coh = 1;
    if (sum > 1e-12) { this.x = (ar - al) / sum; this.coh = Math.max(-1, Math.min(1, pc / (al * ar + 1e-20))); }
  }
  // The front pair becomes front, centre, surrounds and ceiling. Each bin gets a position in a square
  // field (x: left..right, y: rear..front).
  decode(t, p) {
    const { N, yr, yi } = this, wrap = p.fsWrap / 2, g = this.gain;
    const Lr = this.xr[FL], Li = this.xi[FL], Rr = this.xr[FR], Ri = this.xi[FR];
    for (let k = 0; k <= N / 2; k++) {
      const lr = Lr[k], li = Li[k], rr = Rr[k], ri = Ri[k];
      const el = lr * lr + li * li, er = rr * rr + ri * ri;
      this.pair(0, k, lr, li, rr, ri, el, er);
      const coh = this.coh; let x = this.x;
      // A hard-panned source has no usable phase: keep it in front.
      let y = 1 - (1 - coh) * (1 - Math.abs(x * x * x));
      if (p.fsFocus !== 0) {
        const r = Math.max(Math.abs(x), Math.abs(y));
        if (r > 1e-9) {
          const nr = p.fsFocus > 0 ? 1 - Math.pow(Math.max(0, 1 - r), 1 + 3 * p.fsFocus) : r * (1 + 0.8 * p.fsFocus);
          x *= nr / r; y *= nr / r;
        }
      }
      if (p.fsWrap !== 90) {
        const r = Math.max(Math.abs(x), Math.abs(y));
        const deg = Math.atan2(x, y) * 180 / Math.PI, a = Math.abs(deg);
        const w = (a <= 45 ? a / 45 * wrap : wrap + (a - 45) / 135 * (180 - wrap)) * Math.PI / 180;
        const sx = Math.sin(w) * (deg < 0 ? -1 : 1), sy = Math.cos(w);
        const e = r / Math.max(Math.abs(sx), Math.abs(sy));
        x = sx * e; y = sy * e;
      }
      y = 1 - (1 - y - p.fsShift) * p.fsDepth;
      y = y > 1 ? 1 : y < -1 ? -1 : y;

      let gf = 1, gs = 0, gb = 0;
      if (t.side || t.back) {
        const w = (y + 1) * Math.PI / 4;
        gf = Math.sin(w); gs = Math.cos(w);
        if (!t.side) { gb = gs; gs = 0; }
        else if (t.back) { // what is behind goes to the backs; ambience has no direction, all four share it
          const v = Math.max(-y, (1 - Math.abs(coh)) * 0.5, 0) * Math.PI / 2;
          gb = gs * Math.sin(v); gs *= Math.cos(v);
        }
      }
      const xf = Math.max(-1, Math.min(1, x * p.fsFrontSep)), xr = Math.max(-1, Math.min(1, x * p.fsRearSep));
      let l, r, c = 0;
      if (t.centre) {
        const w = Math.abs(xf) * Math.PI / 2, ci = p.fsCenter;
        const cg = Math.cos(w), sg = Math.sin(w);
        c = cg * ci;
        const spill = cg * Math.sqrt(1 - ci * ci) * H;
        l = spill + (xf < 0 ? sg : 0); r = spill + (xf > 0 ? sg : 0);
      } else { const w = (xf + 1) * Math.PI / 4; l = Math.cos(w); r = Math.sin(w); }
      const tr = (xr + 1) * Math.PI / 4, rl = Math.cos(tr), rrg = Math.sin(tr);
      const d = t.top ? p.upHeight * Math.sqrt(Math.max(0, 1 - Math.abs(coh))) * 0.5 : 0;

      // Unit phasors; total magnitude keeps the bin's energy.
      const ml = Math.sqrt(el) + 1e-20, mr = Math.sqrt(er) + 1e-20, mag = Math.sqrt(el + er);
      const ulr = lr / ml * mag, uli = li / ml * mag, urr = rr / mr * mag, uri = ri / mr * mag;
      if (t.stage) {
        yr[FL][k] = gf * l * ulr; yi[FL][k] = gf * l * uli;
        yr[FR][k] = gf * r * urr; yi[FR][k] = gf * r * uri;
      }
      if (t.centre) {
        const cr = lr + rr, ci = li + ri, w = gf * c * mag / (Math.sqrt(cr * cr + ci * ci) + 1e-20);
        yr[FC][k] = w * cr; yi[FC][k] = w * ci;
      }
      if (t.side) {
        const a = gs * rl * p.upRear, b = gs * rrg * p.upRear;
        yr[SL][k] = a * ulr; yi[SL][k] = a * uli; yr[SR][k] = b * urr; yi[SR][k] = b * uri;
      }
      if (t.back) {
        const a = gb * rl * p.upRear, b = gb * rrg * p.upRear;
        if (t.side) this.spread(0, k, BL, a * ulr, a * uli, b * urr, b * uri);
        else { yr[BL][k] = a * ulr; yi[BL][k] = a * uli; yr[BR][k] = b * urr; yi[BR][k] = b * uri; }
      }
      if (t.top) {
        this.spread(1, k, TFL, d * rl * ulr, d * rl * uli, d * rrg * urr, d * rrg * uri);
        if (t.pair < 0) this.spread(2, k, TBL, d * rl * ulr, d * rl * uli, d * rrg * urr, d * rrg * uri);
      }
    }
  }
  spread(q, k, c, lr, li, rr, ri) {
    const a = this.dr[q][k], b = this.di[q][k];
    this.yr[c][k] = lr * a - li * b; this.yi[c][k] = lr * b + li * a;
    this.yr[c + 1][k] = rr * a - ri * b; this.yi[c + 1][k] = rr * b + ri * a;
  }
  // The only pair of surrounds becomes sides and backs, and the rear of the ceiling. What the two have in
  // common belongs behind the listener, what sits in one of them stays at that side, ambience goes to both.
  divide(t, p) {
    const { N, yr, yi } = this, c = t.rear;
    const Lr = this.xr[c], Li = this.xi[c], Rr = this.xr[c + 1], Ri = this.xi[c + 1];
    for (let k = 0; k <= N / 2; k++) {
      const lr = Lr[k], li = Li[k], rr = Rr[k], ri = Ri[k];
      this.pair(1, k, lr, li, rr, ri, lr * lr + li * li, rr * rr + ri * ri);
      const x = this.x, coh = this.coh;
      if (t.split) {
        const w = (0.5 + 0.5 * coh) * (1 - Math.abs(x * x * x)) * Math.PI / 2, s = Math.cos(w), b = Math.sin(w);
        yr[SL][k] = s * lr; yi[SL][k] = s * li; yr[SR][k] = s * rr; yi[SR][k] = s * ri;
        this.spread(0, k, BL, b * lr, b * li, b * rr, b * ri);
      }
      if (t.top) {
        const d = p.upHeight * Math.sqrt(Math.max(0, 1 - Math.abs(coh))) * 0.5;
        this.spread(2, k, TBL, d * lr, d * li, d * rr, d * ri);
      }
    }
  }
  // Adds the channels of one matrix row one after the other. What a channel has in common with the sum so
  // far is turned into phase with it, so nothing cancels, and the level is set so that powers add up.
  // Unrelated channels come out exactly as from the plain matrix.
  fold(o, t, row) {
    const { N, zr, zi } = this, a = this.slow, base = 4 * NB, half = N / 2;
    let step = 0;
    const slot = t.folds.indexOf(o) * 8;
    const add = (c) => {
      const g = row[c];
      if (!g) return;
      const made = t.made[c], xr = made ? this.yr[c] : this.xr[c], xi = made ? this.yi[c] : this.xi[c];
      if (step === 0) { for (let k = 0; k <= half; k++) { zr[k] = g * xr[k]; zi[k] = g * xi[k]; } step = 1; return; }
      const at = (slot + step++) % base, es = this.es[at], ev = this.ev[at], cr = this.cr[at], ci = this.ci[at];
      for (let k = 0; k <= half; k++) {
        const sr = zr[k], si = zi[k], vr = g * xr[k], vi = g * xi[k];
        const e = es[k] = a * es[k] + (1 - a) * (sr * sr + si * si), v = ev[k] = a * ev[k] + (1 - a) * (vr * vr + vi * vi);
        const pr = cr[k] = a * cr[k] + (1 - a) * (vr * sr + vi * si), pi = ci[k] = a * ci[k] + (1 - a) * (vi * sr - vr * si);
        const c2 = (pr * pr + pi * pi) / (e * v + 1e-30);
        if (c2 <= 0.3 || e < 1e-20) { zr[k] = sr + vr; zi[k] = si + vi; continue; } // chance likeness of unrelated sounds
        const s = Math.sqrt(Math.min(1, (c2 - 0.3) / 0.7)), w = s / Math.sqrt(c2) / e;
        const hr = pr * w, hi = pi * w, h = Math.sqrt(hr * hr + hi * hi) - hr;
        const G = Math.sqrt((e + v) / (e + v + 2 * s * Math.sqrt(e * v)));
        zr[k] = G * (sr + vr + h * sr + hi * si); zi[k] = G * (si + vi + h * si - hi * sr);
      }
    };
    add(o);
    for (let c = 0; c < NB; c++) if (c !== o) add(c);
  }
  pack(r, i, first) {
    const { N, re, im } = this;
    for (let k = 0; k <= N / 2; k++) {
      const edge = k === 0 || k === N / 2, a = r[k], b = edge ? 0 : i[k];
      if (first) { re[k] = a; im[k] = b; if (!edge) { re[N - k] = a; im[N - k] = -b; } }
      else { re[k] -= b; im[k] += a; if (!edge) { re[N - k] += b; im[N - k] += a; } }
    }
  }
  inverse(a, b) {
    const { N, S, hop, re, im, wout } = this;
    this.fft.run(re, im, 1);
    const s = 2 * hop / S / N, from = N - S;
    for (const [ch, buf] of [[a, re], [b, im]]) {
      if (ch === undefined) continue;
      const o = this.ola[ch];
      o.copyWithin(0, hop); o.fill(0, S - hop);
      for (let i = 0; i < S; i++) o[i] += buf[from + i] * wout[i] * s;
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
// channels (12) -> target speakers coefficients
function fitMatrix(src, dst, p) {
  const m = Array.from({ length: NB }, () => new Float64Array(NB));
  const inDst = (c) => dst.includes(c), inSrc = (c) => src.includes(c);
  const add = (o, i, g) => { m[o][i] += g; };
  if (src.length === 1) { // mono arrives on FC; feed both fronts unless a centre exists
    if (inDst(FC)) add(FC, FC, 1); else { add(FL, FC, 1); add(FR, FC, 1); }
    return m;
  }
  const folds = src.some((c) => lost(c, src, dst));
  const rs = p.downInvert ? -1 : 1;
  for (const c of src) {
    if (inDst(c)) { add(c, c, folds && (c === FL || c === FR) ? p.downFront : 1); continue; }
    const right = c & 1, front = right ? FR : FL;
    if (c === FC) { add(FL, FC, p.downCenter); add(FR, FC, p.downCenter); }
    else if (c === LFE) { add(FL, LFE, p.downLfe); add(FR, LFE, p.downLfe); }
    else if (c === FL || c === FR) add(FC, c, 0.5);
    else if (c in OTHER) {
      const alt = OTHER[c];
      if (inDst(alt)) add(alt, c, inSrc(alt) ? H : 1); else add(front, c, rs * p.downRear);
    } else {
      const sur = right ? SR : SL, back = right ? BR : BL;
      const to = c <= TFR ? front : inDst(sur) ? sur : inDst(back) ? back : front;
      add(to, c, H * (to === front ? p.downRear : 1));
    }
  }
  if (dst.length === 1) for (let i = 0; i < NB; i++) { m[FC][i] = i === FC ? p.downCenter : 0.5 * (m[FL][i] + m[FR][i]); }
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
const PLAIN = { downFront: 1, downCenter: H, downRear: H, downLfe: 0, downInvert: false };

// What has to happen between a source layout and the speakers. Depends on both, never on one alone.
function plan(n, p, dst) {
  const mixer = p.engine === 'mixer', up = mixer && p.upMode !== 'off', has = (c) => dst.includes(c);
  const real = layoutFor(n), twin = n === 1 && (!mixer || (up && dst.length > 2)); // mono as two equal fronts
  const src = twin ? layoutFor(2) : real, from = (c) => src.includes(c);
  const pair = from(SL) ? (from(BL) ? -2 : SL) : from(BL) ? BL : -1; // the only surrounds; -1: none, -2: both pairs
  const can = up && from(FL);
  const t = {
    n, twin, src, pair, mode: p.upMode,
    centre: can && has(FC) && !from(FC),
    side: can && pair === -1 && has(SL), back: can && pair === -1 && has(BL),
    split: can && pair >= 0 && has(SL) && has(BL),
    top: can && has(TFL) && !from(TFL),
    low: can && has(LFE) && !from(LFE),
  };
  t.stage = t.centre || t.side || t.back; // the front pair itself changes
  const add = [[t.centre, FC], [t.side, SL], [t.side, SR], [t.back, BL], [t.back, BR], [t.split, SL], [t.split, SR], [t.split, BL], [t.split, BR], [t.top, TFL], [t.top, TFR], [t.top, TBL], [t.top, TBR]].filter((x) => x[0]).map((x) => x[1]);
  t.made = Array.from({ length: NB }, (_, c) => add.includes(c) || (t.stage && (c === FL || c === FR)));
  const all = Array.from({ length: NB }, (_, c) => c).filter((c) => from(c) || add.includes(c));
  let m;
  if (!mixer) {
    m = Array.from({ length: NB }, (_, o) => { const r = new Float64Array(NB); if (has(o)) for (let i = 0; i < 8; i++) r[i] = p.matrix[o][i]; return r; });
    if (p.matrixNormalize) normalizeRows(m, src);
  } else {
    m = fitMatrix(n === 1 && !twin ? real : all, dst, p);
    if (p.normalize) normalizeRows(m, all);
  }
  const fine = p.upMode === 'freesurround', used = (o) => m[o].reduce((a, v) => a + (v !== 0), 0);
  t.folds = mixer && p.downMode === 'adaptive' ? dst.filter((o) => o !== LFE && used(o) > 1) : [];
  t.front = fine && (t.stage || t.top); t.rear = fine && pair >= 0 && (t.split || t.top) ? pair : -1;
  t.quick = !fine && (add.length > 0);
  t.outs = dst.filter((o) => t.folds.includes(o) || (fine && t.made[o]));
  const need = (c) => (t.front && (c === FL || c === FR)) || (t.rear >= 0 && (c === t.rear || c === t.rear + 1)) || t.folds.some((o) => m[o][c]);
  t.ins = all.filter((c) => need(c) && (from(c) || t.quick));
  if (!fine) t.made = t.made.map(() => false); // made before the transform, so read like any other channel
  t.key = [n, p.engine, p.upMode, t.folds, t.outs].join();
  t.kind = !mixer ? 'matrix' : add.length && dst.length > src.length ? 'upmix' : n > 1 && src.some((c) => lost(c, src, dst)) ? 'downmix' : add.length || t.low ? 'upmix' : 'pass';
  return { t, m };
}

// From the channels of one source layout to the speakers. The engine owns two and crossfades between
// them when the source changes.
class Path {
  constructor(sampleRate, dst, plainN, plainTo) {
    this.field = new Field(sampleRate); this.dst = dst; this.plainN = plainN; this.plainTo = plainTo; this.t = null;
    const mk = (len) => Array.from({ length: NB }, () => new Float64Array(len));
    this.src = mk(128); this.bus = mk(128); this.whole = mk(128); this.out = mk(128); this.fit = mk(128); this.low = new Float64Array(128); this.now = new Float64Array(128);
    this.ring = Array.from({ length: NB + 1 }, () => new Float64Array(8192));
    this.dry = Array.from({ length: plainN }, () => new Float32Array(128));
    this.held = Array.from({ length: plainN }, () => new Float32Array(8192)); this.at = 0;
  }
  reset() {
    this.field.reset(); this.cur = null; this.at = 0;
    for (const list of [this.ring, this.held]) for (const b of list) b.fill(0);
  }
  use({ t, m }, p) {
    this.t = t; this.goal = m; this.p = p;
    this.lag = t.outs.length ? this.field.S : 0;
    if (!this.cur) this.cur = m.map((r) => Float64Array.from(r));
    if (this.plainN) {
      const q = fitMatrix(layoutFor(t.n), this.plainTo, PLAIN);
      if (t.n === 1) { for (const r of q) r.fill(0); q[FL][FC] = q[FR][FC] = 1; }
      this.plain = q;
    }
  }
  // `g0` to `g1`: fade of the input. The sound field answers late, so fading its output would not do.
  process(input, n, g0, g1) {
    const { src, bus, t, p } = this, map = input.length ? layoutFor(input.length) : [], // empty: nothing connected yet
      at = (c) => map.indexOf(c);
    for (const c of layoutFor(t.n)) {
      const b = src[c]; let i = at(c);
      if (i < 0 && c in OTHER && !layoutFor(t.n).includes(OTHER[c])) i = at(OTHER[c]);
      // The path that fades out must not notice that the source has changed to or from mono.
      if (input.length === 1 && t.n > 1) i = c <= FR ? 0 : -1;
      if (t.n === 1 && input.length > 1) for (let k = 0; k < n; k++) b[k] = 0.5 * (input[0][k] + input[1][k]) + (i < 0 ? 0 : input[i][k]);
      else if (i >= 0) b.set(input[i]);
      else b.fill(0);
      if (g0 !== 1) for (let k = 0; k < n; k++) b[k] *= g0 + (g1 - g0) * k / n;
    }
    if (this.plainN) this.compare(n);
    const list = t.src;
    if (t.twin) { bus[FL].set(src[FC]); bus[FR].set(src[FC]); } else for (const c of list) bus[c].set(src[c]);
    const now = this.now;
    if (t.low) for (let k = 0; k < n; k++) now[k] = (bus[FL][k] + bus[FR][k]) * H + (list.includes(FC) ? bus[FC][k] : 0); else now.fill(0);
    if (t.quick) this.expand(n);
    if (this.lag) {
      // Everything waits for the sound field, the bass included.
      const late = (ring, b) => { for (let k = 0; k < n; k++) { const w = (this.at + k) & 8191; ring[w] = b[k]; b[k] = ring[(w - this.lag) & 8191]; } };
      for (const c of t.ins) this.whole[c].set(bus[c]);
      for (let c = 0; c < NB; c++) if (list.includes(c) || t.quick) late(this.ring[c], bus[c]);
      late(this.ring[NB], now);
      this.field.process(this.whole, this.out, n, t, this.goal, p);
    }
    this.low.set(now);
    this.at = (this.at + n) & 8191;
    for (const o of this.dst) {
      const b = this.fit[o], cur = this.cur[o], goal = this.goal[o], done = t.folds.includes(o), made = !done && t.outs.includes(o);
      if (done) b.set(this.out[o]); else b.fill(0);
      for (let i = 0; i < NB; i++) {
        const a = cur[i], z = a + (goal[i] - a) * 0.2;
        cur[i] = Math.abs(goal[i] - z) < 1e-6 ? goal[i] : z;
        if (done || (a === 0 && z === 0)) continue;
        const s = made && i === o ? this.out[o] : bus[i], d = (z - a) / n;
        for (let k = 0; k < n; k++) b[k] += s[k] * (a + d * k);
      }
    }
  }
  // Same delay as the processed sound, so switching between the two does not skip.
  compare(n) {
    const map = layoutFor(this.plainN);
    for (let c = 0; c < this.plainN; c++) {
      const q = this.held[c], row = this.plain[map[c]], o = this.dry[c];
      for (let k = 0; k < n; k++) {
        let x = 0;
        for (let i = 0; i < NB; i++) if (row[i]) x += row[i] * this.src[i][k];
        q[(this.at + k) & 8191] = x;
        o[k] = q[(this.at + k - this.lag) & 8191];
      }
    }
  }
  // The simple modes, without delay: copies, or the difference between the two channels.
  expand(n) {
    const { bus, t, p } = this, copy = p.upMode === 'copy', inv = p.upInvert ? -1 : 1, split = t.side && t.back ? H : 1, h = p.upHeight * 0.5;
    for (let k = 0; k < n; k++) {
      const l = bus[FL][k], r = bus[FR][k], s = (l - r) * 0.5;
      const rl = (copy ? l : s + p.frontInRear * l) * p.upRear, rr = (copy ? r : -s + p.frontInRear * r) * p.upRear * inv;
      if (t.stage) { bus[FL][k] = l + p.rearInFront * rl; bus[FR][k] = r + p.rearInFront * rr; }
      if (t.centre) bus[FC][k] = (l + r) * 0.5 * p.upCenter;
      if (t.side) { bus[SL][k] = rl * split; bus[SR][k] = rr * split; }
      if (t.back) { bus[BL][k] = rl * split; bus[BR][k] = rr * split; }
      if (t.top) { bus[TFL][k] = bus[TBL][k] = rl * h; bus[TFR][k] = bus[TBR][k] = rr * h; }
      if (t.pair >= 0 && (t.split || t.top)) {
        const a = bus[t.pair][k], b = bus[t.pair + 1][k], d = (a - b) * 0.5;
        if (t.split) { bus[SL][k] = bus[BL][k] = a * H; bus[SR][k] = bus[BR][k] = b * H; }
        if (t.top) { bus[TBL][k] = (copy ? a : d + p.frontInRear * a) * h; bus[TBR][k] = (copy ? b : -d + p.frontInRear * b) * h; }
      }
    }
  }
}

const FADE = 8; // blocks
class MixEngine {
  constructor(sampleRate, params, outN, plainN = 0, speakers = null) {
    this.sr = sampleRate; this.srcN = 0; this.plainN = plainN;
    this.map = layoutFor(outN); this.dst = speakers ? this.map.filter((c) => speakers.includes(NAMES[c])) : this.map;
    this.loud = new Loudness(sampleRate, this.dst); this.level = new Leveler(sampleRate); this.lev = 1;
    const to = plainN === this.map.length ? this.dst : layoutFor(plainN);
    this.path = new Path(sampleRate, this.dst, plainN, to); this.old = new Path(sampleRate, this.dst, plainN, to);
    this.age = -1; this.low = new Float64Array(128);
    this.lp = Array.from({ length: NB }, () => new LR4()); this.hp = Array.from({ length: NB }, () => new LR4());
    this.dly = Array.from({ length: NB }, () => new Float32Array(16384)); this.dp = 0;
    this.vol = null;
    this.set(params);
  }
  get lag() { return this.path.lag; }
  get kind() { return this.path.t.kind; }
  set(p) {
    this.p = p;
    for (const f of this.lp) f.set('lp', p.bassFreq, this.sr);
    for (const f of this.hp) f.set('hp', p.bassFreq, this.sr);
    this.want = plan(this.srcN || 2, p, this.dst);
  }
  // Takes the wanted plan into use: at once if only levels change, else through the other path.
  follow() {
    const w = this.want, now = this.path;
    if (!now.t || !this.playing) now.reset();
    else if (w.t.key !== now.t.key) {
      if (this.age >= 0) return; // one change at a time
      this.path = this.old; this.old = now; this.path.reset(); this.age = 0;
    }
    this.path.use(w, this.p); this.want = null;
  }
  process(input, output, n, plain) {
    const cnt = input.length;
    if (cnt && cnt !== this.srcN) { this.srcN = cnt; this.want = plan(cnt, this.p, this.dst); }
    if (this.want) this.follow();
    if (cnt) this.playing = true;
    const p = this.p, dst = this.dst, { path, old } = this, out = path.fit;
    const ramp = (t) => Math.min(1, Math.max(0, t / FADE)), a = this.age < 0 ? FADE : this.age;
    path.process(input, n, ramp(a), ramp(a + 1));
    this.low.set(path.low);
    if (this.age >= 0) {
      // The old path plays on until the new one answers.
      const from = path.lag / n, z0 = 1 - ramp(a - from), z1 = 1 - ramp(a + 1 - from);
      old.process(input, n, 1, 1);
      const mix = (b, x) => { for (let k = 0; k < n; k++) b[k] += x[k] * (z0 + (z1 - z0) * k / n); };
      for (const c of dst) mix(out[c], old.fit[c]);
      mix(this.low, old.low); path.dry.forEach((b, c) => mix(b, old.dry[c]));
      if (++this.age >= from + FADE) this.age = -1;
    }
    if (plain) for (let c = 0; c < plain.length; c++) plain[c].set(path.dry[c]);
    if (p.engine === 'mixer') {
      this.width(out, n);
      if (dst.includes(LFE)) this.sub(out, n, dst);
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
  width(out, n) {
    const w = this.p.width; if (w === 1) return;
    const l = out[FL], r = out[FR];
    for (let k = 0; k < n; k++) { const m = (l[k] + r[k]) * 0.5, s = (l[k] - r[k]) * 0.5 * w; l[k] = m + s; r[k] = m - s; }
  }
  sub(out, n, dst) {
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
    } else if (p.subUpVolume > 0) { // bass for a source without a subwoofer channel
      const lp = this.lp[LFE], low = this.low;
      for (let k = 0; k < n; k++) lfe[k] += lp.run(low[k]) * p.subUpVolume;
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
    const size = 2 ** Math.ceil(Math.log2(sampleRate * 0.34)); // the longest delays: 300 ms for the lips, 30 ms of calibration
    this.line = Array.from({ length: channels }, () => new Float32Array(size)); this.at = 0;
    this.sync = this.syncTo = this.goalS = 0; this.x = 1; // `x`: how far the fade from `sync` to `syncTo` is
    this.gain = new Float64Array(channels).fill(1); this.late = new Float64Array(channels); this.first = true;
    this.set(o);
  }
  set(o) {
    if ('on' in o) this.lim.on = o.on;
    if ('bypass' in o && o.bypass !== this.bypass) { this.bypass = o.bypass; this.hold = 30; }
    if ('sync' in o) { this.goalS = Math.round((o.sync || 0) * this.sr / 1000); if (this.first) this.sync = this.syncTo = this.goalS; }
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
    const w1 = this.line[0].length - 1;
    // A delay for the lips can jump by a lot: fade to the new place instead of stretching the sound.
    if (this.x >= 1) { this.sync = this.syncTo; if (this.goalS !== this.sync) { this.syncTo = this.goalS; this.x = 0; } }
    const sa = this.sync, sb = this.syncTo, x0 = this.x, x1 = this.x = sa === sb ? 1 : Math.min(1, x0 + n / (this.sr * 0.02));
    for (let c = 0; c < this.n; c++) {
      const x = wet[c], y = dry[c], z = this.buf[c], q = this.line[c], g0 = this.gain[c], g1 = this.gain[c] = g0 + (this.goalG[c] - g0) * 0.2;
      let late = this.late[c]; const to = this.goalD[c];
      for (let i = 0; i < n; i++) {
        const t = i / n, b = b0 + (b1 - b0) * t, s = s0 + (s1 - s0) * t;
        q[(this.at + i) & w1] = s * ((x ? x[i] * (1 - b) : 0) + (y && b ? y[i] * b * (m0 + (m - m0) * t) : 0));
        if (late !== to) { const e = to - late; late = Math.abs(e) < 0.05 ? to : late + Math.sign(e) * 0.05; }
        const f = Math.floor(late), r = late - f, p = this.at + i - f - sa;
        let v = r ? q[p & w1] * (1 - r) + q[(p - 1) & w1] * r : q[p & w1];
        if (sa !== sb) { const p = this.at + i - f - sb, u = r ? q[p & w1] * (1 - r) + q[(p - 1) & w1] * r : q[p & w1]; v += (u - v) * (x0 + (x1 - x0) * t); }
        z[i] = v * (g0 + (g1 - g0) * t);
      }
      this.late[c] = late;
    }
    this.at = (this.at + n) & w1;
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

// Which channels carry a programme. Players and systems often hand over a 5.1 or 7.1 stream whatever
// they play, so the real layout has to be read from the sound. New channels count at once. Channels that
// fall silent need patience, since a film can rest its surrounds: little when a pause announced a new
// programme or when only the front pair is left, more when the answer is less clear.
class Detector {
  constructor() { this.age = new Float64Array(NB).fill(Infinity); this.n = 2; this.sides = true; this.quiet = 0; this.heard = 0; this.patience = 1; this.since = Infinity; }
  // Layout of the channels heard in the last `h` seconds. `exact`: also 3.0 and 4.0.
  layout(h, exact) {
    const on = (c) => this.age[c] < h, sides = on(SL) || on(SR), backs = on(BL) || on(BR), mid = on(FC), low = on(LFE);
    if (on(TFL) || on(TFR) || on(TBL) || on(TBR)) return sides && backs ? 12 : 10;
    if (sides && backs) return 8;
    if (!sides && !backs && !mid && !low) return 2;
    return exact && !low && mid !== (sides || backs) ? (mid ? 3 : 4) : 6;
  }
  covers(c) {
    const n = this.n;
    if (c <= FR) return true;
    if (c === FC) return n !== 2 && n !== 4;
    if (c === LFE) return n >= 6;
    if (c >= TFL) return n >= 10;
    return n === 8 || n === 12 || (n > 3 && (c >= SL) === this.sides);
  }
  // `live[c]`: channel c is not silent. `most`: channels of the stream. Returns whether anything plays.
  step(live, most, dt) {
    if (!live.some((v) => v)) {
      this.quiet += dt;
      if (this.quiet >= 0.25) { this.age.fill(Infinity); this.heard = 0; this.patience = 1; this.since = Infinity; }
      return false;
    }
    this.quiet = 0; this.heard += dt; this.since += dt;
    let more = false;
    for (let c = 0; c < NB; c++) { this.age[c] = live[c] ? 0 : this.age[c] + dt; if (live[c] && !this.covers(c)) more = true; }
    if (most <= 2) { this.n = most; return true; }
    if (more) {
      if (this.n <= 2 && this.since < 5) this.patience = Math.min(8, this.patience * 2); // we were too quick
      this.n = this.layout(3, false);
    } else if (this.n !== 2 && this.heard >= 0.3 && this.layout(this.patience, false) === 2) { this.n = 2; this.since = this.heard < 1 ? Infinity : 0; }
    else if (this.n >= 8 && this.heard >= 1) this.n = this.layout(3, false);
    else if (this.n === 6 && this.heard >= 4) this.n = Math.min(6, this.layout(10, true));
    if (live[SL] || live[SR]) this.sides = true; else if ((live[BL] || live[BR]) && this.age[SL] >= 3 && this.age[SR] >= 3) this.sides = false;
    return true;
  }
  // Position in the stream of channel `c` of the detected layout.
  from(c) { return this.n === 8 || this.n === 12 || c < BL || c > SR ? c : (c & 1) + (this.sides ? SL : BL); }
}

if (typeof registerProcessor === 'function') {
  registerProcessor('sweet-spot-mixer', class extends AudioWorkletProcessor {
    constructor(o) {
      super();
      this.e = new MixEngine(sampleRate, o.processorOptions.params, o.outputChannelCount[0], o.outputChannelCount[1], o.processorOptions.speakers);
      this.shown = this.e.dst.map((c) => this.e.map.indexOf(c));
      this.mi = new Meter(sampleRate); this.mo = new Meter(sampleRate); this.t = 0; this.live = true;
      this.d = new Detector(); this.none = new Float32Array(128);
      this.port.onmessage = ({ data }) => { if (data.params) this.e.set(data.params); if (data.fresh) this.e.level.fresh(); if (data.stop) this.live = false; };
    }
    // The stream reduced to the channels that carry the programme.
    source(i) {
      if (!i.length) return i;
      const map = layoutFor(i.length), d = this.d, live = NAMES.map((_, c) => { const x = i[map.indexOf(c)]; return !!x && x.some((v) => v > 1e-6 || v < -1e-6); });
      d.step(live, i.length, 128 / sampleRate);
      if (i.length > 2 && i.length < 6 && d.n !== 2) return i; // these say what they are
      return layoutFor(d.n).map((c) => i[map.indexOf(d.from(c))] || (i.length === 1 && c <= FR ? i[0] : this.none));
    }
    process([stream], [o, plain]) {
      const i = this.source(stream);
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
} else if (typeof module !== 'undefined') module.exports = { Meter, MixEngine, Detector, plan, Limiter, Loudness, Leveler, OutStage, lufs, FFT, fitMatrix, LAYOUT };
