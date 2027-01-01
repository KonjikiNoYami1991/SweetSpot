// The "?" beside a label: what it does, in plain words. Shown under the pointer or the keyboard, and kept by a click.
(() => {
  const box = document.createElement('div');
  box.id = 'tip'; box.setAttribute('role', 'tooltip'); box.hidden = true;
  let at = null, kept = false;
  const hide = () => { at = null; kept = false; box.hidden = true; };
  const show = (b) => {
    if (!box.isConnected) document.body.append(box);
    at = b; box.textContent = b.dataset.tip; box.hidden = false;
    box.style.left = box.style.top = '0';
    const r = b.getBoundingClientRect(), w = box.offsetWidth, h = box.offsetHeight, W = document.documentElement.clientWidth, H = innerHeight, gap = 6;
    box.style.left = `${Math.max(gap, Math.min(W - w - gap, r.left + r.width / 2 - w / 2))}px`;
    // Above when there is no room below; over the line itself when there is none at all.
    box.style.top = `${r.bottom + gap + h <= H ? r.bottom + gap : r.top - gap - h >= 0 ? r.top - gap - h : Math.max(0, H - h - gap)}px`;
  };
  globalThis.Tip = (label, text) => {
    const b = document.createElement('button');
    b.type = 'button'; b.className = 'q'; b.textContent = '?'; b.dataset.tip = text;
    b.setAttribute('aria-label', `${label}: ${text}`);
    b.onpointerenter = (e) => { if (e.pointerType !== 'touch' && !kept) show(b); };
    b.onpointerleave = () => { if (!kept) hide(); };
    b.onfocus = () => { if (b.matches(':focus-visible')) show(b); };
    b.onblur = hide;
    b.onclick = (e) => { e.preventDefault(); if (kept && at === b) return hide(); show(b); kept = true; };
    return b;
  };
  document.addEventListener('pointerdown', (e) => { if (kept && e.target !== at) hide(); });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !box.hidden) { e.preventDefault(); hide(); } });
  document.addEventListener('scroll', (e) => { if (e.target !== box) (at && kept ? show(at) : hide()); }, true);
  addEventListener('resize', hide);
})();
