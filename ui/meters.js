// One VU meter per channel: bar = VU level, line = peak held for 1.5 s. Scale -60..0 dBFS.
class Meters {
  static NAMES = {
    1: ['M'], 2: ['L', 'R'], 3: ['L', 'R', 'C'], 4: ['FL', 'FR', 'BL', 'BR'], 5: ['FL', 'FR', 'C', 'SL', 'SR'],
    6: ['FL', 'FR', 'C', 'LFE', 'SL', 'SR'], 8: ['FL', 'FR', 'C', 'LFE', 'BL', 'BR', 'SL', 'SR'],
    10: ['FL', 'FR', 'C', 'LFE', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'],
    12: ['FL', 'FR', 'C', 'LFE', 'BL', 'BR', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'],
  };
  constructor(box) {
    this.box = box; this.key = ''; this.rows = [];
    box.setAttribute('role', 'img'); box.setAttribute('aria-label', 'VU meter');
  }
  static db(v) { return v > 0 ? 20 * Math.log10(v) : -Infinity; }
  static pos(d) { return Math.max(0, Math.min(1, 1 + d / 60)); }
  layout(n, names) {
    const mk = (cls, ...kids) => { const e = document.createElement('div'); e.className = cls; e.append(...kids); return e; };
    this.rows = Array.from({ length: n }, (_, i) => {
      const fill = mk('fill'), hold = mk('hold'), db = mk('db');
      const root = mk('ch', db, mk('track', fill, hold), mk('name', names[i] || String(i + 1)));
      return { root, fill, hold, db, top: 0, at: 0 };
    });
    const scale = mk('scale', ...[0, -6, -12, -18, -30, -45, -60].map((d) => { const s = document.createElement('span'); s.textContent = d; s.style.bottom = `${Meters.pos(d) * 100}%`; return s; }));
    this.box.parentNode.style.setProperty('--n', n || 2);
    this.box.replaceChildren(...(n ? [scale] : []), ...this.rows.map((r) => r.root));
  }
  // `speakers` names the channels when the layout is not one of the standard ones.
  draw(m, speakers) {
    const n = m ? m.vu.length : 0, names = speakers && speakers.length === n && n > 2 ? speakers.map((c) => (c === 'FC' ? 'C' : c)) : Meters.NAMES[n] || [];
    if (`${n}${names}` !== this.key) { this.key = `${n}${names}`; this.layout(n, names); }
    const now = performance.now();
    this.rows.forEach((r, i) => {
      if (m.peak[i] >= r.top || now - r.at > 1500) { r.top = m.peak[i]; r.at = now; }
      const top = Meters.db(r.top);
      r.fill.style.setProperty('--v', Meters.pos(Meters.db(m.vu[i])).toFixed(3));
      r.hold.style.setProperty('--p', Meters.pos(top).toFixed(3));
      r.hold.classList.toggle('over', top > -0.1);
      r.db.textContent = top > -60 ? top.toFixed(0) : '–';
    });
  }
}
globalThis.Meters = Meters;
