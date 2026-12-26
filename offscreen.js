// Capture mode: Chrome hands over the tab as stereo at most, whatever the page plays.
// Offscreen documents only get chrome.runtime, so settings arrive by message.
const NS = globalThis.SweetSpot;
const tabs = new Map();
const stop = (id) => {
  const t = tabs.get(id);
  if (!t) return;
  tabs.delete(id);
  t.chain.teardown();
  t.stream.getTracks().forEach((k) => k.stop());
  t.ctx.close();
};
const start = async (id, streamId, params) => {
  stop(id);
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { mandatory: { chromeMediaSource: 'tab', chromeMediaSourceId: streamId } } });
  try {
    const ctx = new AudioContext({ latencyHint: 'balanced' });
    await NS.load(ctx);
    await ctx.resume();
    const chain = new NS.Chain(ctx, params);
    ctx.createMediaStreamSource(stream).connect(chain.input);
    tabs.set(id, { ctx, chain, stream });
    stream.getAudioTracks()[0].onended = () => { stop(id); chrome.runtime.sendMessage({ to: 'background', cmd: 'ended', tabId: id }); };
  } catch (e) { stream.getTracks().forEach((k) => k.stop()); throw e; }
};
chrome.runtime.onMessage.addListener((m, _s, reply) => {
  if (m.to !== 'offscreen') return;
  if (m.cmd === 'start') { start(m.tabId, m.streamId, m.params).then(() => reply({ ok: true }), (e) => reply({ error: String(e) })); return true; }
  if (m.cmd === 'stop') { stop(m.tabId); reply({ left: tabs.size }); }
  if (m.cmd === 'params' && tabs.has(m.tabId)) tabs.get(m.tabId).chain.update(m.params);
  if (m.cmd === 'compare') { if (tabs.has(m.tabId)) tabs.get(m.tabId).chain.compare(m.value); reply(true); }
  if (m.cmd === 'status') { const t = tabs.get(m.tabId); reply(t ? { mode: 'capture', ...t.chain.status() } : null); }
});
