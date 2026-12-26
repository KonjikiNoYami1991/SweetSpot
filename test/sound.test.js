// node --test test/sound.test.js
const test = require('node:test'), assert = require('node:assert');
for (const f of ['defaults', 'rules', 'sound']) require(`../lib/${f}.js`);
const NS = globalThis.SweetSpot, { cleanAll, settingsFor, paramsFor, siteOf, clean } = NS;

test('settings saved by older versions still load', () => {
  const all = cleanAll({ settings: { profile: 'soundbar', downCenter: 1.1 } });
  assert.equal(all.settings.downCenter, 1.1); assert.equal(all.settings.levelOn, false);
  assert.deepEqual(settingsFor(all, 'a.com'), all.settings);
  assert.deepEqual(paramsFor(all).calibration, {});
});
test('a site preset changes the sound there and nowhere else', () => {
  const all = cleanAll({ settings: { profile: 'soundbar', volume: 3, levelOn: true }, siteSound: { 'a.com': { ref: 'night', edits: { upRear: 0.9, levelOn: false, profile: 'stereo' } } } });
  const s = settingsFor(all, 'video.a.com');
  assert.equal(s.fsCenter, 1); assert.equal(s.upRear, 0.9); assert.equal(s.volume, 3);
  assert.equal(s.profile, 'soundbar'); assert.equal(s.levelOn, true); // device and listener choices are shared
  assert.equal(settingsFor(all, 'b.com').upRear, 0.8);
});
test('own presets keep mixer, matrix and volume, and can be used by a site', () => {
  const all = cleanAll({ settings: { profile: 's51' }, presets: [{ name: '  Sera   film ', sound: { volume: -4, engine: 'matrix', profile: 's71' } }, { name: 'Sera film' }, { name: '' }], siteSound: { 'a.com': { ref: 'u:Sera film' }, 'b.com': { ref: 'u:gone' }, 'about:x': { ref: 'night' } } });
  assert.equal(all.presets.length, 1); assert.ok(!('profile' in all.presets[0].sound));
  const s = settingsFor(all, 'a.com'); assert.equal(s.volume, -4); assert.equal(s.engine, 'matrix'); assert.equal(s.profile, 's51');
  assert.equal(siteOf(all, 'b.com'), null); assert.deepEqual(settingsFor(all, 'b.com'), all.settings); assert.ok(!('about:x' in all.siteSound));
});
test('calibration belongs to the device profile and is clamped', () => {
  const all = cleanAll({ settings: { profile: 's51' }, calibration: { s51: { FL: [99, -5], SR: [0, 4], XX: [1, 1], FC: [0, 0] }, nope: { FL: [1, 1] } }, siteSound: { 'a.com': { ref: 'night' } } });
  assert.deepEqual(all.calibration, { s51: { FL: [6, 0], SR: [0, 4] } });
  assert.deepEqual(paramsFor(all, 'a.com').calibration, all.calibration.s51);
});
test('names that look like object internals are harmless', () => {
  const all = cleanAll({ presets: [{ name: '__proto__', sound: {} }], siteSound: { 'a.com': { ref: 'constructor' } } });
  assert.equal(all.presets[0].name, '__proto__'); assert.equal(siteOf(all, 'a.com'), null);
});
