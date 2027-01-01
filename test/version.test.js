// App, extension, release and pages carry one number. It is written in two files: here they are compared.
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path');
const read = (f) => fs.readFileSync(path.join(__dirname, '..', f), 'utf8');
const { version } = JSON.parse(read('manifest.json'));
test('the app has the version of the extension', () => {
  assert.equal(/\[workspace\.package\][^[]*?\nversion = "(.+?)"/.exec(read('desktop/Cargo.toml'))[1], version);
  for (const [, name, v] of read('desktop/Cargo.lock').matchAll(/name = "(sweet[\w-]*)"\nversion = "(.+?)"/g)) assert.equal(v, version, name);
});
test('the pages describe this version', () => {
  for (const f of ['README.md', 'README.it.md', 'docs/guide.md', 'docs/guide.it.md', 'docs/desktop.md', 'docs/desktop.it.md']) assert.ok(read(f).includes(version), f);
});
