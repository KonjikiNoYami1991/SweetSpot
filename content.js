// Direct mode: takes the media element's own channels, before the browser folds them to stereo.
(() => {
  const NS = globalThis.SweetSpot;
  if (NS.direct) return;
  let ctx = null, ready = null, active = false, auto = false, params = null, host = null, bypass = false;
  const sources = new WeakMap(); // element -> MediaElementAudioSourceNode (can only be created once)
  const chains = new Map();      // element -> Chain
  const quiet = new WeakMap();

  const media = (root = document, out = []) => {
    for (const el of root.querySelectorAll('*')) {
      if (el instanceof HTMLMediaElement) out.push(el);
      const sr = chrome.dom && chrome.dom.openOrClosedShadowRoot
        ? (el instanceof HTMLElement ? chrome.dom.openOrClosedShadowRoot(el) : null)
        : el.openOrClosedShadowRoot || el.shadowRoot; // Firefox exposes it on the element
      if (sr) media(sr, out);
    }
    return out;
  };
  // Cross-origin media without CORS would come out silent, and the hijack cannot be undone: refuse it.
  const usable = (el) => {
    if (el.srcObject) return false;
    const url = el.currentSrc || el.src;
    if (!url) return null;
    if (/^(blob|data):/.test(url) || el.crossOrigin !== null) return true;
    try { return new URL(url, location.href).origin === location.origin; } catch { return false; }
  };
  const attach = (el) => {
    if (!active || chains.has(el) || !ctx || ctx.state !== 'running') return;
    if (!sources.has(el) && !usable(el)) return;
    if (auto && el.paused) return; // nobody asked for this one: leave it alone until it plays
    // Build everything first: once the element is taken over, a failure would leave it silent.
    let chain;
    try {
      chain = new NS.Chain(ctx, params, bypass);
      if (!sources.has(el)) sources.set(el, ctx.createMediaElementSource(el));
    } catch { if (chain) chain.teardown(); return; }
    const src = sources.get(el);
    src.disconnect();
    src.connect(chain.input);
    chains.set(el, chain);
  };
  const scan = () => media().forEach(attach);
  const settled = (p, ms) => Promise.race([p, new Promise((r) => setTimeout(r, ms))]);
  // The audio context is opened only when there is something to play through it.
  const open = async () => {
    if (!ctx) {
      ctx = new AudioContext({ latencyHint: 'balanced' });
      NS.prepare(ctx, params);
      ctx.onstatechange = () => { if (active && ctx.state === 'running') scan(); }; // may start late
    }
    ready = ready || NS.load(ctx);
    try { await ready; } catch (e) { ready = null; throw e; }
    await settled(ctx.resume(), 400);
    if (active) scan();
  };
  const onPlay = (e) => { const el = e.composedPath()[0]; if (el instanceof HTMLMediaElement && !el.paused && (sources.has(el) || usable(el))) open().catch(() => {}); };
  const onLoad = (e) => { const c = chains.get(e.composedPath()[0]); if (c) c.fresh(); };
  const wake = () => { if (active && media().some((el) => !el.paused && !chains.has(el) && usable(el))) open().catch(() => {}); };
  const wakeOn = ['pointerdown', 'keydown'];

  const start = async (byItself = false, site = null) => {
    host = site; bypass = false;
    params = NS.paramsFor(await NS.stored(), host);
    auto = byItself;
    const list = media(), ok = list.filter((el) => sources.has(el) || usable(el));
    if (!ok.length && !auto) return { attached: 0, seen: list.length };
    active = true;
    document.addEventListener('play', onPlay, true);
    document.addEventListener('loadeddata', onPlay, true);
    document.addEventListener('loadstart', onLoad, true);
    for (const t of wakeOn) window.addEventListener(t, wake, true);
    if (auto && !ok.some((el) => !el.paused)) return { attached: 0, seen: list.length, armed: true };
    try { await open(); } catch (e) { if (!auto) stop(); return { attached: 0, seen: list.length, error: String(e), armed: auto }; }
    const waiting = ctx.state !== 'running';
    if (!waiting && !chains.size && !auto) { stop(); return { attached: 0, seen: list.length }; }
    return { attached: chains.size, seen: list.length, waiting, armed: auto };
  };
  const stop = () => {
    active = false;
    document.removeEventListener('play', onPlay, true);
    document.removeEventListener('loadeddata', onPlay, true);
    document.removeEventListener('loadstart', onLoad, true);
    for (const t of wakeOn) window.removeEventListener(t, wake, true);
    for (const [el, chain] of chains) {
      chain.teardown();
      const s = sources.get(el);
      s.disconnect();
      ctx.destination.channelCount = 2;
      ctx.destination.channelInterpretation = 'speakers';
      s.connect(ctx.destination); // plain playback again
    }
    chains.clear();
  };
  const status = () => {
    if (!active) return null;
    for (const el of chains.keys()) if (!el.isConnected && el.paused) { chains.get(el).teardown(); chains.delete(el); }
    const playing = [...chains].find(([el]) => !el.paused) || [...chains][0];
    if (!playing) {
      const live = media().filter((el) => !el.paused && !el.muted);
      const can = live.some((el) => usable(el) !== false);
      return { mode: 'direct', waiting: can && !!ctx && ctx.state !== 'running', refused: live.length > 0 && !can, idle: !live.length };
    }
    const [el, chain] = playing, s = chain.status();
    const heard = s.meter && s.meter.input.peak.some((v) => v > 1e-7);
    if (heard || el.paused || el.muted || !el.volume) quiet.delete(el);
    else if (!quiet.has(el)) quiet.set(el, Date.now());
    return { mode: 'direct', waiting: ctx.state !== 'running', silent: quiet.has(el) && Date.now() - quiet.get(el) > 4000, ...s };
  };
  NS.onStored((all) => { params = NS.paramsFor(all, host); for (const c of chains.values()) c.update(params); });
  chrome.runtime.onMessage.addListener((m, _s, reply) => {
    if (m.to !== 'content') return;
    if (m.cmd === 'status') { const s = status(); if (s) reply(s); }
    if (m.cmd === 'compare') { bypass = m.value; for (const c of chains.values()) c.compare(bypass); reply(true); }
    if (m.cmd === 'stop') { stop(); reply(true); }
  });
  NS.direct = { start, stop };
})();
