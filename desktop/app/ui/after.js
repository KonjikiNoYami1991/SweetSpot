// The app's own texts, laid over the extension's; and a tray menu in the same language.
(() => {
  const load = I18N.load.bind(I18N), t = I18N.t.bind(I18N);
  let own = APP_STRINGS.en;
  const fill = (s, a) => s.replace(/\{(\d)\}/g, (_, i) => a[i - 1]);
  I18N.load = async (choice) => {
    await globalThis.SweetSpotReady;
    const lang = await load(choice);
    own = APP_STRINGS[lang] || APP_STRINGS.en;
    window.__TAURI__.core.invoke('menu', { show: own.menuShow, quit: own.menuQuit, on: t('turnOn') });
    return lang;
  };
  I18N.t = (k, ...a) => (own[k] ? fill(own[k], a) : t(k, ...a));
})();
