// Builds the audio graph: input -> mixer worklet -> (binaural renderer) -> limiter -> speakers.
(() => {
  const NS = globalThis.SweetSpot;
  // Firefox content scripts live in a separate compartment: hand plain data over explicitly.
  const give = (o) => (typeof cloneInto === 'function' ? cloneInto(o, window) : o);
  // Firefox reports devices with more than 8 channels but then plays nothing on them (measured on Gecko 162, Linux).
  const FIREFOX = /\bFirefox\//.test(navigator.userAgent);
  const maxOut = (ctx) => Math.min(ctx.destination.maxChannelCount, FIREFOX ? 8 : 32);
  // Azimuths of the virtual 7.1 room, in Chromium's 7.1 channel order (FL FR FC LFE BL BR SL SR).
  const ROOM = [-30, 30, 0, null, -145, 145, -100, 100];

  const binaural = (ctx, from, to) => {
    const split = ctx.createChannelSplitter(8);
    // Two ears hear every virtual speaker: trim so loudness stays close to plain stereo.
    const trim = ctx.createGain(); trim.gain.value = 0.6;
    from.connect(split); trim.connect(to);
    const nodes = [split, trim];
    ROOM.forEach((az, ch) => {
      let n;
      if (az === null) { n = ctx.createGain(); n.gain.value = 0.7; }
      else {
        const a = az * Math.PI / 180;
        n = new PannerNode(ctx, { panningModel: 'HRTF', distanceModel: 'linear', rolloffFactor: 0, positionX: Math.sin(a), positionY: 0, positionZ: -Math.cos(a) });
      }
      split.connect(n, ch); n.connect(trim); nodes.push(n);
    });
    return nodes;
  };

  class Chain {
    constructor(ctx, params, bypass = false) { this.ctx = ctx; this.params = params; this.bypass = bypass; this.input = ctx.createGain(); this.input.channelCountMode = 'max'; this.input.channelInterpretation = 'discrete'; this.build(); }
    build() {
      this.teardown();
      const { ctx, params } = this, max = maxOut(ctx);
      const r = this.route = { ...NS.route(params.profile, max), max };
      ctx.destination.channelCount = r.device;
      ctx.destination.channelCountMode = 'explicit';
      ctx.destination.channelInterpretation = 'discrete';
      const mixer = this.mixer = new AudioWorkletNode(ctx, 'sweet-spot-mixer', give({ numberOfOutputs: 2, outputChannelCount: [r.bus, r.device], channelCountMode: 'max', channelInterpretation: 'discrete', processorOptions: { params, speakers: r.speakers } }));
      mixer.port.onmessage = ({ data }) => { this.meter = data; this.onmeter && this.onmeter(data); this.refresh(); };
      const lim = this.limiter = new AudioWorkletNode(ctx, 'sweet-spot-limiter', give({ numberOfInputs: 2, outputChannelCount: [r.device], channelCount: r.device, channelCountMode: 'explicit', channelInterpretation: r.virtual ? 'speakers' : 'discrete', processorOptions: this.last() }));
      this.input.connect(mixer);
      if (r.virtual) this.extra = binaural(ctx, mixer, lim); else mixer.connect(lim, 0, 0);
      mixer.connect(lim, 1, 1); // the plain sound, for comparison
      lim.connect(ctx.destination);
    }
    teardown() {
      this.meter = null;
      if (!this.mixer) return;
      this.input.disconnect();
      for (const n of [this.mixer, this.limiter, ...(this.extra || [])]) n.disconnect();
      for (const n of [this.mixer, this.limiter]) n.port.postMessage(give({ stop: true }));
      this.mixer = this.limiter = this.extra = null;
    }
    update(params) {
      this.params = params;
      const r = NS.route(params.profile, maxOut(this.ctx));
      if (!this.mixer || r.device !== this.route.device || r.virtual !== this.route.virtual || r.bus !== this.route.bus) return this.build();
      this.route = { ...r, max: maxOut(this.ctx) };
      this.mixer.port.postMessage(give({ params }));
      this.limiter.port.postMessage(give(this.last()));
    }
    last() { return { on: this.params.limiter, calibration: this.params.calibration || {}, bypass: !!this.bypass }; }
    compare(v) { this.bypass = v; if (this.limiter) this.limiter.port.postMessage(give({ bypass: v })); }
    fresh() { if (this.mixer) this.mixer.port.postMessage(give({ fresh: true })); } // another programme starts
    // The output device can change while playing.
    refresh() { if (this.mixer && maxOut(this.ctx) !== this.route.max) this.build(); }
    status() { this.refresh(); return { route: this.route, meter: this.meter, bypass: !!this.bypass }; }
  }

  Object.assign(NS, {
    Chain,
    // Asking for the final channel count before playback starts spares a gap while the device reopens.
    prepare: (ctx, params) => { ctx.destination.channelCount = NS.route(params.profile, maxOut(ctx)).device; },
    load: (ctx) => ctx.audioWorklet.addModule(chrome.runtime.getURL('lib/worklet.js')),
    stored: async () => NS.cleanAll(await chrome.storage.local.get(NS.STORES)),
    onStored: (fn) => chrome.storage.onChanged.addListener((c, area) => { if (area === 'local' && NS.STORES.some((k) => c[k])) NS.stored().then(fn); }),
  });
})();
