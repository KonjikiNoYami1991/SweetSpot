// Stand-alone meter window: the popup closes as soon as you click elsewhere, this one stays.
const tabId = Number(new URLSearchParams(location.search).get('tab')), $ = (id) => document.getElementById(id);
const inVu = new Meters($('inBars')), outVu = new Meters($('outBars'));
const LAYOUT = globalThis.SweetSpot.NAMES;
const poll = async () => {
  const st = await chrome.runtime.sendMessage({ to: 'background', cmd: 'status', tabId }).catch(() => null);
  const m = st && st.meter, r = st && st.route;
  $('srcN').textContent = m && m.srcN ? LAYOUT[m.srcN] || m.srcN : '–';
  $('outN').textContent = r ? (r.virtual ? `${LAYOUT[r.bus]} → 2.0` : r.name) : '–';
  inVu.draw(m && m.input); outVu.draw(m && m.output, r && r.speakers);
  setTimeout(poll, 80);
};
(async () => {
  await I18N.load((await chrome.storage.local.get('lang')).lang);
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = I18N.t(e.dataset.t); });
  poll();
})();
