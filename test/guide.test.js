// node --test test/guide.test.js
// The guides must describe every control with the label, range and starting value the panel really has.
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path');
for (const f of ['defaults', 'rules', 'sound']) require(`../lib/${f}.js`);
const { TRIM, DELAY, FIELDS, PRESETS, PROFILES } = globalThis.SweetSpot;
const root = path.join(__dirname, '..'), read = (f) => fs.readFileSync(path.join(root, f), 'utf8');

const popup = read('ui/popup.js');
const TABS = Function(`return ${/const TABS = (\{[\s\S]*?\n\});/.exec(popup)[1]}`)();
const FIXED = Function(`return ${/const FIXED = (\{.*?\});/.exec(popup)[1]}`)();
const LANGS = {
  en: { file: 'docs/guide.md', to: (a, b) => `${a} to ${b}`, on: 'on', off: 'off', num: String },
  it: { file: 'docs/guide.it.md', to: (a, b) => `da ${a} a ${b}`, on: 'attivo', off: 'spento', num: (v) => String(v).replace('.', ',') },
};
for (const [lang, L] of Object.entries(LANGS)) {
  const msgs = JSON.parse(read(`_locales/${lang}/messages.json`)), t = (k) => FIXED[k] || msgs[k].message, text = read(L.file);
  const section = (title) => { const s = text.split(/^## /m).find((x) => x.startsWith(`${title}\n`)); assert.ok(s, `section ${title}`); return s; };
  const row = (title, label) => { const l = section(title).split('\n').find((x) => x.startsWith(`| **${label}** |`)); assert.ok(l, `${title}: ${label}`); return l.split('|').slice(1, -1).map((x) => x.trim()); };

  test(`${lang}: every control`, () => {
    const seen = ['profile'];
    for (const [tab, list] of Object.entries(TABS)) for (const [k, unit] of list.filter(Array.isArray)) {
      const [def, a, b] = FIELDS[k], [, range, start, what, when] = row(t(`tab_${tab}`), t(k));
      seen.push(k);
      if (typeof def === 'boolean') { assert.equal(range, `${L.on}, ${L.off}`, k); assert.equal(start, def ? L.on : L.off, k); }
      else if (Array.isArray(a)) { assert.equal(range, a.map((v) => t(`${k}_${v}`)).join(', '), k); assert.equal(start, t(`${k}_${def}`), k); }
      else { assert.equal(range, L.to(L.num(a), L.num(b)) + (unit === '°' ? '°' : unit ? ` ${unit}` : ''), k); assert.equal(start, L.num(def), k); }
      assert.ok(what && when, k);
    }
    assert.deepEqual(seen.sort(), Object.keys(FIELDS).sort());
  });
  test(`${lang}: profiles, presets, automatic start, messages`, () => {
    for (const p of Object.keys(PROFILES)) row(t('device'), t(`p_${p}`));
    const title = lang === 'en' ? 'Presets' : 'Preset';
    for (const [p, set] of Object.entries(PRESETS)) {
      const said = row(title, t(`pr_${p}`))[1];
      const want = Object.entries(set).filter(([k, v]) => v !== FIELDS[k][0]).map(([k, v]) => `${t(k).replace(/ \(.*/, '')} ${L.num(v)}`);
      for (const w of want) assert.ok(said.includes(w), `${p}: ${w}`);
      assert.equal((said.match(/ \d+(?:[.,]\d+)?(?=[.,]? |[.,]?$)/g) || []).length, want.length, `${p}: extra values`);
    }
    for (const k of ['ruleSite', 'rulePreset', 'ruleTab', 'ruleOther', 'ruleList', 'ruleAllow']) row(t('tab_rules'), t(k));
    for (const k of ['calLevel', 'calDelay', 'calCycle', 'calReset']) row(t('calTitle'), t(k));
    for (const k of Object.keys(msgs).filter((x) => /^st[A-Z]/.test(x) && !['stLinux', 'stWindows'].includes(x))) {
      const first = t(k).split(/\{\d\}|\.(?: |$)/)[0].trim();
      assert.ok(text.includes(first), `${k}: ${first}`);
    }
  });
  test(`${lang}: calibration ranges`, () => { for (const [k, r, u] of [['calLevel', TRIM, 'dB'], ['calDelay', DELAY, 'ms']]) assert.equal(row(t('calTitle'), t(k))[1], `${L.to(...r)} ${u}`); });
  test(`${lang}: links and pictures`, () => {
    const slug = (h) => h.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').trim().replace(/\s/g, '-');
    const heads = [...text.matchAll(/^#+ (.+)$/gm)].map((m) => slug(m[1]));
    for (const [, a] of text.matchAll(/\]\(#([^)]+)\)/g)) assert.ok(heads.includes(a), `#${a}`);
    for (const [, src] of text.matchAll(/<img src="([^"]+)"/g)) assert.ok(fs.existsSync(path.join(root, 'docs', src)), src);
    for (const f of fs.readdirSync(path.join(root, 'docs/guide', lang))) assert.ok(text.includes(`guide/${lang}/${f}`), `unused ${f}`);
  });
}
