// Browser language by default, with a manual override (chrome.i18n alone cannot be switched).
(() => {
  const LANGS = {
    en: 'English', it: 'Italiano', es: 'Español', fr: 'Français', de: 'Deutsch', pt_BR: 'Português', nl: 'Nederlands', pl: 'Polski',
    ru: 'Русский', uk: 'Українська', tr: 'Türkçe', ar: 'العربية', fa: 'فارسی', hi: 'हिन्दी', bn: 'বাংলা', id: 'Bahasa Indonesia',
    vi: 'Tiếng Việt', th: 'ไทย', ja: '日本語', ko: '한국어', zh_CN: '简体中文', zh_TW: '繁體中文',
  };
  const pick = (tag) => {
    const t = tag.replace('-', '_');
    if (LANGS[t]) return t;
    const [base, ...rest] = t.split('_');
    if (base === 'zh') return /TW|HK|MO|Hant/.test(rest.join('_')) ? 'zh_TW' : 'zh_CN';
    if (base === 'pt') return 'pt_BR';
    return LANGS[base] ? base : 'en';
  };
  let msgs = {}, base = {};
  const read = async (l) => (await fetch(chrome.runtime.getURL(`_locales/${l}/messages.json`))).json();
  globalThis.I18N = {
    LANGS,
    async load(choice) {
      const lang = LANGS[choice] ? choice : pick(chrome.i18n.getUILanguage());
      [msgs, base] = await Promise.all([read(lang), read('en')]);
      document.documentElement.lang = lang.replace('_', '-');
      document.documentElement.dir = lang === 'ar' || lang === 'fa' ? 'rtl' : 'ltr';
      return lang;
    },
    t(k, ...a) { const m = msgs[k] || base[k]; return (m ? m.message : k).replace(/\{(\d)\}/g, (_, i) => a[i - 1]); },
  };
})();
