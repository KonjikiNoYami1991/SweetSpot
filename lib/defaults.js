// Shared settings schema. Ranges are enforced here so imported presets cannot push the DSP out of bounds.
(() => {
  const FIELDS = {
    profile:     ['stereo', ['stereo', 's21', 's30', 's31', 'quad', 's41', 's50', 's51', 's71', 'soundbar', 's514', 's714', 'headphones', 'headset71']],
    source:      ['auto', ['auto', 'direct', 'capture']],
    engine:      ['mixer', ['mixer', 'matrix']],
    volume:      [0, -24, 12],
    width:       [1, 0, 2],
    limiter:     [true],
    syncDelay:   [0, 0, 300], // ms, on everything: for sound that comes before the picture
    // Constant volume: moves programmes towards the target (LUFS), boosting by levelMax dB at most
    levelOn:     [false],
    levelTarget: [-20, -30, -14],
    levelMax:    [6, 0, 12],
    // Downmix (linear coefficients, as in foobar2000's Channel Mixer)
    // adaptive: per frequency, in phase and with constant power; standard: the fixed matrix, no delay
    downMode:    ['adaptive', ['adaptive', 'standard']],
    downFront:   [1, 0, 2],
    downCenter:  [0.71, 0, 2],
    downRear:    [0.71, 0, 2],
    downLfe:     [0, 0, 2],
    downInvert:  [false],
    normalize:   [true],
    // Upmix
    upMode:      ['freesurround', ['off', 'copy', 'surround', 'freesurround']],
    upCenter:    [0.7, 0, 2],
    upRear:      [0.8, 0, 2],
    frontInRear: [0.2, 0, 1],
    rearInFront: [0, 0, 1],
    upInvert:    [false],
    upHeight:    [0.5, 0, 1],
    rearDelay:   [0, 0, 40],
    // FreeSurround-style sound field
    fsCenter:    [0.7, 0, 1],
    fsShift:     [0, -1, 1],
    fsDepth:     [1, 0, 5],
    fsWrap:      [90, 0, 360],
    fsFocus:     [0, -1, 1],
    fsFrontSep:  [1, 0, 2],
    fsRearSep:   [1, 0, 2],
    // Subwoofer
    useSub:      [true],
    subVolume:   [1, 0, 2],
    subUpVolume: [0.5, 0, 2],
    bassRedir:   [false],
    bassFreq:    [90, 40, 200],
    satIntact:   [false],
  };
  const identity = () => Array.from({ length: 12 }, (_, o) => Array.from({ length: 8 }, (_, i) => (o === i ? 1 : 0)));
  const defaults = () => {
    const s = {};
    for (const k in FIELDS) s[k] = FIELDS[k][0];
    s.matrix = identity();
    s.matrixNormalize = true;
    return s;
  };
  const clean = (raw) => {
    const s = defaults();
    if (!raw || typeof raw !== 'object') return s;
    for (const k in FIELDS) {
      const [def, a, b] = FIELDS[k];
      const v = raw[k];
      if (typeof def === 'boolean') { if (typeof v === 'boolean') s[k] = v; }
      else if (Array.isArray(a)) { if (a.includes(v)) s[k] = v; }
      else if (typeof v === 'number' && Number.isFinite(v)) s[k] = Math.min(b, Math.max(a, v));
    }
    if (typeof raw.matrixNormalize === 'boolean') s.matrixNormalize = raw.matrixNormalize;
    if (Array.isArray(raw.matrix)) {
      s.matrix = s.matrix.map((row, o) => row.map((d, i) => {
        const v = raw.matrix[o] && raw.matrix[o][i];
        return typeof v === 'number' && Number.isFinite(v) ? Math.min(2, Math.max(-2, v)) : d;
      }));
    }
    return s;
  };
  const PRESETS = {
    standard: {},
    dialogue: { downCenter: 1.2, downRear: 0.5, downLfe: 0, fsCenter: 1, upCenter: 1 },
    movie:    { downCenter: 0.71, downRear: 0.71, downLfe: 0.5, upMode: 'freesurround', fsCenter: 1, fsDepth: 1.3, subUpVolume: 0.7 },
    music:    { downCenter: 0.71, downRear: 0.6, upMode: 'freesurround', fsCenter: 0.3, fsWrap: 110, upRear: 0.6 },
    night:    { downCenter: 1.3, downRear: 0.4, downLfe: 0, useSub: true, subVolume: 0.3, subUpVolume: 0, fsCenter: 1, upRear: 0.4 },
  };
  // What each profile wants to send. `virtual` = we render 7.1.4 to two ears ourselves.
  // `only` = the speakers that really exist: browsers have no reliable stream for 2.1, 3.0, 3.1, 4.1
  // and 5.0, so those travel in a 5.1 stream whose other channels stay silent.
  const PROFILES = {
    stereo:     { group: 'speakers', want: [2] },
    s21:        { group: 'speakers', want: [6, 2], name: '2.1', only: ['FL', 'FR', 'LFE'] },
    s30:        { group: 'speakers', want: [6, 2], name: '3.0', only: ['FL', 'FR', 'FC'] },
    s31:        { group: 'speakers', want: [6, 2], name: '3.1', only: ['FL', 'FR', 'FC', 'LFE'] },
    quad:       { group: 'speakers', want: [4, 2] },
    s41:        { group: 'speakers', want: [6, 4, 2], name: '4.1', only: ['FL', 'FR', 'LFE', 'SL', 'SR'] },
    s50:        { group: 'speakers', want: [6, 2], name: '5.0', only: ['FL', 'FR', 'FC', 'SL', 'SR'] },
    s51:        { group: 'speakers', want: [6, 2] },
    s71:        { group: 'speakers', want: [8, 6, 2] },
    soundbar:   { group: 'speakers', want: [8, 6, 2], enough: 6 },
    s514:       { group: 'speakers', want: [10, 8, 6, 2] },
    s714:       { group: 'speakers', want: [12, 10, 8, 6, 2] },
    headphones: { group: 'headphones', want: [2], virtual: 12 },
    headset71:  { group: 'headphones', want: [8, 6, 2] },
  };
  const CHANNELS = {
    1: ['FC'], 2: ['FL', 'FR'], 3: ['FL', 'FR', 'FC'], 4: ['FL', 'FR', 'BL', 'BR'], 5: ['FL', 'FR', 'FC', 'SL', 'SR'],
    6: ['FL', 'FR', 'FC', 'LFE', 'SL', 'SR'], 8: ['FL', 'FR', 'FC', 'LFE', 'BL', 'BR', 'SL', 'SR'],
    10: ['FL', 'FR', 'FC', 'LFE', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'],
    12: ['FL', 'FR', 'FC', 'LFE', 'BL', 'BR', 'SL', 'SR', 'TFL', 'TFR', 'TBL', 'TBR'],
  };
  const NAMES = { 1: '1.0', 2: '2.0', 3: '3.0', 4: '4.0', 5: '5.0', 6: '5.1', 7: '6.1', 8: '7.1', 10: '5.1.4', 12: '7.1.4' };
  const route = (profile, max) => {
    const p = PROFILES[profile] || PROFILES.stereo;
    const device = p.want.find((n) => n <= max) || Math.min(2, max), part = device === 6 && p.only;
    return {
      device, bus: p.virtual || device, virtual: !!p.virtual, short: device < (p.enough || p.want[0]),
      name: part ? p.name : NAMES[device] || String(device), speakers: part || CHANNELS[p.virtual || device], ends: part || CHANNELS[device],
    };
  };
  globalThis.SweetSpot = Object.assign(globalThis.SweetSpot || {}, { FIELDS, defaults, clean, PRESETS, PROFILES, NAMES, CHANNELS, route });
})();
