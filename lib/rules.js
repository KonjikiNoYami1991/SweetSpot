// Which tabs start by themselves. Order: tab lock, manual choice on this site, saved site, "other sites".
(() => {
  const VALUES = ['on', 'off'];
  // Accepts a full address or a bare name typed by hand; returns null for browser pages and nonsense.
  const hostOf = (text) => {
    let raw = String(text || '').trim();
    if (!raw || /\s/.test(raw)) return null;
    if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(raw)) raw = `https://${raw}`;
    let u;
    try { u = new URL(raw); } catch { return null; }
    if (!/^https?:$/.test(u.protocol) || !u.hostname || /[*%]/.test(u.hostname)) return null;
    return u.hostname.replace(/^www\.(?=.+\.)/, '').replace(/\.$/, '');
  };
  const cleanRules = (raw) => {
    const out = { sites: {}, other: raw && raw.other === 'on' ? 'on' : 'manual' };
    const sites = raw && typeof raw.sites === 'object' && raw.sites ? raw.sites : {};
    for (const k of Object.keys(sites)) { const h = hostOf(k); if (h && VALUES.includes(sites[k])) out.sites[h] = sites[k]; }
    return out;
  };
  // A saved site also covers its subdomains; the most specific entry wins.
  const siteKey = (rules, host) => {
    for (let h = host; h; h = h.includes('.') ? h.slice(h.indexOf('.') + 1) : '') if (Object.hasOwn(rules.sites, h)) return h;
    return null;
  };
  const decide = ({ rules, host = null, lock = null, manual = null }) => {
    if (lock) return { on: lock === 'on', why: 'lock' };
    if (manual && manual.host === host) return { on: manual.v === 'on', why: 'manual' };
    const key = host && siteKey(rules, host);
    if (key) return { on: rules.sites[key] === 'on', why: 'site' };
    if (manual && manual.v === 'on') return { on: true, why: 'manual' }; // turned on by hand: follows the tab
    return { on: rules.other === 'on', why: rules.other === 'on' ? 'other' : null };
  };
  const origin = (host) => (/^\[|^\d+(\.\d+){3}$/.test(host) ? `*://${host}/*` : `*://*.${host}/*`);
  globalThis.SweetSpot = Object.assign(globalThis.SweetSpot || {}, { hostOf, cleanRules, siteKey, decide, origin });
})();
