// Which sound applies where: the general settings, the user's own presets, a preset (and tweaks) per
// site, and the calibration of the speakers.
(() => {
  const NS = globalThis.SweetSpot;
  // These follow the device and the listener, never a preset or a site.
  const SHARED = ['profile', 'source', 'levelOn', 'levelTarget', 'levelMax', 'syncDelay'];
  // Built-in presets also leave these alone. The user's own presets include them.
  const KEPT = [...SHARED, 'engine', 'matrix', 'matrixNormalize', 'volume'];
  const SPEAKERS = ['FL', 'FR', 'FC', 'LFE', 'BL', 'BR', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'];
  const TRIM = [-12, 6], DELAY = [0, 30];

  const without = (s, keys) => { const o = { ...s }; for (const k of keys) delete o[k]; return o; };
  const presetName = (v) => (typeof v === 'string' ? v.replace(/\s+/g, ' ').trim().slice(0, 40) : '');
  const cleanPresets = (raw) => {
    const out = [];
    for (const p of Array.isArray(raw) ? raw : []) {
      const name = presetName(p && p.name);
      if (name && out.length < 100 && !out.some((x) => x.name === name)) out.push({ name, sound: without(NS.clean(p.sound), SHARED) });
    }
    return out;
  };
  // A reference is the key of a built-in preset, or "u:" and the name of one of the user's.
  const presetSound = (ref, mine) => {
    if (typeof ref !== 'string') return null;
    if (ref.startsWith('u:')) { const p = mine.find((x) => x.name === ref.slice(2)); return p ? p.sound : null; }
    return Object.hasOwn(NS.PRESETS, ref) ? { ...without(NS.defaults(), KEPT), ...NS.PRESETS[ref] } : null;
  };
  const cleanSiteSound = (raw) => {
    const out = {};
    for (const [k, v] of Object.entries(raw && typeof raw === 'object' ? raw : {})) {
      const h = NS.hostOf(k);
      if (!h || !v || typeof v.ref !== 'string') continue;
      const all = NS.clean(v.edits), edits = {};
      for (const f of Object.keys(all)) if (!SHARED.includes(f) && v.edits && Object.hasOwn(v.edits, f)) edits[f] = all[f];
      out[h] = { ref: v.ref.slice(0, 42), edits };
    }
    return out;
  };
  const between = (v, [a, b]) => (typeof v === 'number' && Number.isFinite(v) ? Math.min(b, Math.max(a, v)) : 0);
  // { profile: { speaker: [dB, ms] } }. Speakers left at zero are not stored.
  const cleanCalibration = (raw) => {
    const out = {};
    for (const p of Object.keys(NS.PROFILES)) for (const c of SPEAKERS) {
      const v = raw && raw[p] && raw[p][c], pair = [between(v && v[0], TRIM), between(v && v[1], DELAY)];
      if (pair[0] || pair[1]) (out[p] = out[p] || {})[c] = pair;
    }
    return out;
  };
  const STORES = ['settings', 'presets', 'siteSound', 'calibration'];
  const cleanAll = (raw) => ({ settings: NS.clean(raw.settings), presets: cleanPresets(raw.presets), siteSound: cleanSiteSound(raw.siteSound), calibration: cleanCalibration(raw.calibration) });
  const siteOf = (all, host) => { const key = host && NS.siteKey({ sites: all.siteSound }, host); return key && presetSound(all.siteSound[key].ref, all.presets) ? key : null; };
  // The settings in force on a site, ready for the panel.
  const settingsFor = (all, host) => {
    const key = siteOf(all, host);
    if (!key) return all.settings;
    const { ref, edits } = all.siteSound[key];
    return NS.clean({ ...all.settings, ...presetSound(ref, all.presets), ...edits });
  };
  const paramsFor = (all, host) => { const s = settingsFor(all, host); return { ...s, calibration: all.calibration[s.profile] || {} }; };
  Object.assign(NS, { SHARED, KEPT, SPEAKERS, TRIM, DELAY, STORES, without, presetName, presetSound, cleanPresets, cleanSiteSound, cleanCalibration, cleanAll, siteOf, settingsFor, paramsFor });
})();
