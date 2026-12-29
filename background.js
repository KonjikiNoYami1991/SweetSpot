// Chrome runs this as a service worker, Firefox as an event page that already loaded these.
if (typeof importScripts === 'function') importScripts('lib/defaults.js', 'lib/rules.js', 'lib/sound.js');
const CAN_CAPTURE = !!(chrome.tabCapture && chrome.offscreen); // Chrome only
const FILES = ['lib/defaults.js', 'lib/rules.js', 'lib/sound.js', 'lib/hrir.js', 'lib/engine.js', 'content.js'];
const NS = globalThis.SweetSpot;
const stored = async () => NS.cleanAll(await chrome.storage.local.get(NS.STORES));
const paramsOf = async (tabId) => NS.paramsFor(await stored(), await hostOfTab(tabId));
const key = (id) => `tab${id}`;
const getState = async (id) => (await chrome.storage.session.get(key(id)))[key(id)] || null;
const setState = async (id, s) => {
  if (s) await chrome.storage.session.set({ [key(id)]: s }); else await chrome.storage.session.remove(key(id));
  chrome.action.setBadgeText({ tabId: id, text: s ? 'ON' : '' }).catch(() => {});
  chrome.action.setBadgeBackgroundColor({ color: '#c2410c' }).catch(() => {});
};
const offscreen = async () => {
  if (await chrome.offscreen.hasDocument()) return;
  await chrome.offscreen.createDocument({ url: 'offscreen.html', reasons: ['USER_MEDIA', 'AUDIO_PLAYBACK'], justification: 'Process and play the audio of the tab the user turned on.' });
};
const toOff = (m) => chrome.runtime.sendMessage({ to: 'offscreen', ...m });

// `auto` also arms frames that have nothing to play yet.
const inject = async (target, auto) => {
  const host = await hostOfTab(target.tabId);
  await chrome.scripting.executeScript({ target, files: FILES });
  const res = await chrome.scripting.executeScript({ target, func: (a, h) => globalThis.SweetSpot.direct.start(a, h), args: [auto, host] });
  return res.filter((r) => r.result && (r.result.attached || r.result.waiting || r.result.armed)).map((r) => r.frameId);
};
const direct = (tabId, auto = false) => inject({ tabId, allFrames: true }, auto).catch(() => inject({ tabId }, auto));
const capture = async (tabId) => {
  const streamId = await chrome.tabCapture.getMediaStreamId({ targetTabId: tabId });
  await offscreen();
  const r = await toOff({ cmd: 'start', tabId, streamId, params: await paramsOf(tabId) });
  if (r.error) throw new Error(r.error);
};
const stop = async (tabId) => {
  const s = await getState(tabId);
  await setState(tabId, null);
  if (!s) return;
  if (s.mode === 'direct') await Promise.all(s.frames.map((frameId) => chrome.tabs.sendMessage(tabId, { to: 'content', cmd: 'stop' }, { frameId }).catch(() => {})));
  else if (CAN_CAPTURE && await chrome.offscreen.hasDocument()) { const r = await toOff({ cmd: 'stop', tabId }); if (r && !r.left) await chrome.offscreen.closeDocument(); }
};
const start = async (tabId) => {
  await stop(tabId);
  const { source } = (await stored()).settings;
  if (source !== 'capture' || !CAN_CAPTURE) {
    let frames = [];
    try { frames = await direct(tabId); } catch (e) { if (source === 'direct' || !CAN_CAPTURE) return { error: 'unsupported', detail: String(e) }; }
    if (frames.length) { await setState(tabId, { mode: 'direct', frames }); return { mode: 'direct' }; }
    if (source === 'direct' || !CAN_CAPTURE) return { error: CAN_CAPTURE ? 'nodirect' : 'nomedia' };
  }
  try { await capture(tabId); } catch (e) { return { error: 'unsupported', detail: String(e) }; }
  await setState(tabId, { mode: 'capture' });
  return { mode: 'capture' };
};
const status = async (tabId) => {
  const s = await getState(tabId);
  if (!s) return null;
  if (s.mode === 'capture') { if (!(await chrome.offscreen.hasDocument())) return null; return toOff({ cmd: 'status', tabId }); }
  const all = (await Promise.all(s.frames.map((frameId) => chrome.tabs.sendMessage(tabId, { to: 'content', cmd: 'status' }, { frameId }).catch(() => null)))).filter(Boolean);
  const rank = (x) => (x.meter && x.meter.input.peak.some((v) => v > 1e-7) ? 3 : x.route ? 2 : x.waiting || x.refused ? 1 : 0);
  return all.sort((a, b) => rank(b) - rank(a))[0] || null;
};

// --- Saved choices -------------------------------------------------------------------------------
const rules = async () => NS.cleanRules((await chrome.storage.local.get('rules')).rules);
// Firefox keeps the lock inside the tab, so it returns with a restored session. Chrome has no such place.
const TAB_VALUES = !!(chrome.sessions && chrome.sessions.setTabValue);
const session = async (k) => (await chrome.storage.session.get(k))[k] || null;
const keep = (k, v) => (v ? chrome.storage.session.set({ [k]: v }) : chrome.storage.session.remove(k));
const getLock = async (id) => {
  const v = TAB_VALUES ? await chrome.sessions.getTabValue(id, 'lock').catch(() => null) : await session(`lock${id}`);
  return v === 'on' || v === 'off' ? v : null;
};
const setLock = (id, v) => (TAB_VALUES ? (v ? chrome.sessions.setTabValue(id, 'lock', v) : chrome.sessions.removeTabValue(id, 'lock')) : keep(`lock${id}`, v));
const hostOfTab = async (id) => { const tab = await chrome.tabs.get(id).catch(() => null); return tab && tab.url ? NS.hostOf(tab.url) : null; };
const choice = async (id) => {
  const [r, host, lock, manual] = await Promise.all([rules(), hostOfTab(id), getLock(id), session(`manual${id}`)]);
  return { ...NS.decide({ rules: r, host, lock, manual }), host, lock };
};
// Brings one tab in line with the choices that apply to it.
const apply = async (tabId) => {
  const { on } = await choice(tabId), s = await getState(tabId);
  if (!on) { if (s) await stop(tabId); return; }
  if (s && s.mode === 'capture') { await toOff({ cmd: 'params', tabId, params: await paramsOf(tabId) }).catch(() => {}); return setState(tabId, s); } // the badge is cleared by a page load
  const now = s && await status(tabId);
  if (now) return now.bypass ? null : setState(tabId, s);
  const frames = await direct(tabId, true).catch(() => []);
  await setState(tabId, frames.length ? { mode: 'direct', frames } : null);
};
const applyAll = async () => { for (const tab of await chrome.tabs.query({})) inTurn(tab.id, () => apply(tab.id)); };
// A frame has just loaded on an allowed site.
const hello = async (tabId, frameId) => {
  if (!(await choice(tabId)).on) return;
  const s = await getState(tabId);
  if (s && s.mode === 'capture') return;
  if (!(await inject({ tabId, frameIds: [frameId] }, true)).length) return;
  const old = s ? s.frames : [], alive = await Promise.all(old.map((f) => chrome.tabs.sendMessage(tabId, { to: 'content', cmd: 'status' }, { frameId: f }).catch(() => null)));
  await setState(tabId, { mode: 'direct', frames: [...new Set([...old.filter((_, i) => alive[i]), frameId])] });
};
// Steps on the same tab run one after the other, so a reload and a click cannot cross.
const turns = new Map();
const inTurn = (id, fn) => {
  const p = (turns.get(id) || Promise.resolve()).then(fn);
  const quiet = p.catch(() => {}).then(() => { if (turns.get(id) === quiet) turns.delete(id); });
  turns.set(id, quiet);
  return p;
};
const byHand = async (id, v) => keep(`manual${id}`, { v, host: await hostOfTab(id) });
// Switches between our sound and the original one at the same loudness. Turns a sleeping tab on.
const compare = async (id) => {
  const s = await getState(id), now = s && await status(id);
  if (!now) return COMMANDS.start(id);
  const value = !now.bypass, m = { cmd: 'compare', value };
  if (s.mode === 'capture') await toOff({ ...m, tabId: id });
  else await Promise.all(s.frames.map((frameId) => chrome.tabs.sendMessage(id, { to: 'content', ...m }, { frameId }).catch(() => {})));
  chrome.action.setBadgeText({ tabId: id, text: value ? 'A/B' : 'ON' }).catch(() => {});
};
const COMMANDS = {
  compare,
  start: (id) => inTurn(id, async () => { await setLock(id, null); const r = await start(id); if (!r.error) await byHand(id, 'on'); return r; }),
  stop: (id) => inTurn(id, async () => { await setLock(id, null); await byHand(id, 'off'); await stop(id); }),
  lock: (id, m) => inTurn(id, async () => { await setLock(id, m.value); await keep(`manual${id}`, null); await apply(id); }),
  site: async (id, m) => { await keep(`manual${id}`, null); const r = await rules(); if (m.value) r.sites[m.host] = m.value; else delete r.sites[m.host]; await chrome.storage.local.set({ rules: r }); },
  status, choice,
};

chrome.runtime.onMessage.addListener((m, sender, reply) => {
  if (m.to !== 'background') return;
  if (m.cmd === 'ended') { inTurn(m.tabId, async () => { await keep(`manual${m.tabId}`, null); await setState(m.tabId, null); }); return; }
  if (m.cmd === 'hello') { if (sender.tab) inTurn(sender.tab.id, () => hello(sender.tab.id, sender.frameId)).catch(() => {}); return; }
  const f = Object.hasOwn(COMMANDS, m.cmd) && COMMANDS[m.cmd];
  if (!f) return;
  f(m.tabId, m).then((r) => reply(r === undefined ? null : r), (e) => reply({ error: 'unsupported', detail: String(e) }));
  return true;
});
chrome.storage.onChanged.addListener(async (c, area) => {
  if (area !== 'local') return;
  if (c.rules) applyAll();
  if (!CAN_CAPTURE || !NS.STORES.some((k) => c[k]) || !(await chrome.offscreen.hasDocument())) return;
  for (const [k, s] of Object.entries(await chrome.storage.session.get(null))) if (/^tab\d/.test(k) && s.mode === 'capture') { const tabId = +k.slice(3); toOff({ cmd: 'params', tabId, params: await paramsOf(tabId) }).catch(() => {}); }
});
chrome.commands.onCommand.addListener(async (name) => {
  if (name !== 'compare') return;
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (tab) compare(tab.id).catch(() => {});
});
// A page load wipes direct mode: put it back if we still have access, otherwise switch off honestly.
chrome.tabs.onUpdated.addListener((tabId, info) => { if (info.status === 'complete') inTurn(tabId, () => apply(tabId)).catch(() => {}); });
chrome.tabs.onRemoved.addListener((id) => { inTurn(id, async () => { await stop(id); await chrome.storage.session.remove([`lock${id}`, `manual${id}`]); }).catch(() => {}); });

// The greeting script runs only on the sites the user has allowed, and follows every change.
const greet = () => inTurn('greet', async () => {
  const matches = (await chrome.permissions.getAll()).origins || [], old = await chrome.scripting.getRegisteredContentScripts({ ids: ['auto'] });
  if (!matches.length) { if (old.length) await chrome.scripting.unregisterContentScripts({ ids: ['auto'] }); return; }
  const script = { id: 'auto', js: ['auto.js'], matches, allFrames: true, runAt: 'document_end' };
  await (old.length ? chrome.scripting.updateContentScripts([script]) : chrome.scripting.registerContentScripts([script]));
});
const allowed = () => greet().catch(() => {}).then(applyAll);
chrome.permissions.onAdded.addListener(allowed);
chrome.permissions.onRemoved.addListener(allowed);
chrome.runtime.onInstalled.addListener(allowed);
chrome.runtime.onStartup.addListener(allowed);
