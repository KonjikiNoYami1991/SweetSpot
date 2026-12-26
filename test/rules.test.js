// node --test test/rules.test.js
const test = require('node:test'), assert = require('node:assert');
require('../lib/rules.js');
const { hostOf, cleanRules, siteKey, decide, origin } = globalThis.SweetSpot;

test('addresses become site names', () => {
  assert.equal(hostOf('https://www.YouTube.com/watch?v=1'), 'youtube.com');
  assert.equal(hostOf('music.youtube.com'), 'music.youtube.com');
  assert.equal(hostOf('localhost:8080/x'), 'localhost');
  for (const bad of ['', null, 'about:config', 'moz-extension://abc/x', 'file:///tmp/a.mp3', 'two words', '*.example.com']) assert.equal(hostOf(bad), null, String(bad));
});
test('imported rules are checked', () => {
  assert.deepEqual(cleanRules({ sites: { 'www.a.com': 'on', 'b.com': 'maybe', 'x y': 'off' }, other: 'zzz' }), { sites: { 'a.com': 'on' }, other: 'manual' });
  assert.deepEqual(cleanRules(null), { sites: {}, other: 'manual' });
});
test('a site covers its subdomains and the closest entry wins', () => {
  const r = cleanRules({ sites: { 'youtube.com': 'on', 'music.youtube.com': 'off' } });
  assert.equal(siteKey(r, 'm.youtube.com'), 'youtube.com');
  assert.equal(siteKey(r, 'a.music.youtube.com'), 'music.youtube.com');
  assert.equal(siteKey(r, 'notyoutube.com'), null);
  assert.equal(siteKey(r, 'constructor'), null);
});
test('order: tab, manual choice, site, other sites', () => {
  const rules = cleanRules({ sites: { 'a.com': 'off', 'b.com': 'on' }, other: 'on' }), on = (o) => decide({ rules, ...o }).on;
  assert.equal(on({ host: 'a.com' }), false);
  assert.equal(on({ host: 'a.com', lock: 'on' }), true);
  assert.equal(on({ host: 'b.com', lock: 'off' }), false);
  assert.equal(on({ host: 'a.com', manual: { v: 'on', host: 'a.com' } }), true);
  assert.equal(on({ host: 'a.com', manual: { v: 'on', host: 'c.com' } }), false);
  assert.equal(on({ host: 'b.com', manual: { v: 'off', host: 'b.com' } }), false);
  assert.equal(on({ host: 'c.com', manual: { v: 'off', host: 'b.com' } }), true);
  assert.equal(decide({ rules: cleanRules(), host: 'c.com', manual: { v: 'on', host: 'b.com' } }).on, true);
  assert.equal(decide({ rules: cleanRules(), host: 'c.com' }).on, false);
});
test('permission patterns', () => { assert.equal(origin('a.com'), '*://*.a.com/*'); assert.equal(origin('127.0.0.1'), '*://127.0.0.1/*'); });
