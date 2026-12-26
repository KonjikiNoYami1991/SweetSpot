<div align="center">

<img src="../icons/128.png" width="72" alt="Sweet Spot icon">

# Install Sweet Spot

**English** · [Italiano](install.it.md) · [← README](../README.md)

</div>

Download the package for your browser from the [latest release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest).

| Browser | Package | Stays installed? |
|---|---|---|
| [Chrome, Edge, Brave, Opera, Vivaldi](#chrome-edge-brave-opera-vivaldi) | `sweet-spot-<version>-chrome.zip` | Yes |
| [Firefox](#firefox) | `sweet-spot-<version>-firefox.xpi` | **No**, it must be loaded again after every restart |
| [Firefox Developer Edition, Nightly, ESR](#firefox-developer-edition-nightly-esr) | `sweet-spot-<version>-firefox.xpi` | Yes, after setting `xpinstall.signatures.required` to `false` |
| [Safari](#safari) | | Not supported |

Sweet Spot is not in any browser store, so it does not update by itself.

## Chrome, Edge, Brave, Opera, Vivaldi

These browsers share the same engine and use the same package. You need a version based on Chromium 116 or later.

1. Unzip the package. You get a folder named `sweet-spot`. Put it where it can stay: **if you delete or move it, the extension stops working.**
2. Open the extensions page. Type the address in the address bar:

   | Browser | Address |
   |---|---|
   | Chrome | `chrome://extensions` |
   | Edge | `edge://extensions` |
   | Brave | `brave://extensions` |
   | Opera | `opera://extensions` |
   | Vivaldi | `vivaldi://extensions` |

3. Turn on **Developer mode**.
4. Press **Load unpacked** and choose the `sweet-spot` folder.
5. Pin the icon from the extensions menu (the puzzle piece) so that it is always at hand.

The browser may remind you now and then that developer mode is on. That is normal for extensions installed this way.

**Update.** Replace the contents of the same folder with the new version, then press the reload arrow on the Sweet Spot card. Keeping the folder in the same place keeps your settings.

## Firefox

You need Firefox 140 or later on a computer.

> [!IMPORTANT]
> **This package is not signed by Mozilla.** The normal Firefox installs only [signed add-ons](https://support.mozilla.org/kb/add-on-signing-in-firefox) permanently, so for now Sweet Spot can only be loaded as a temporary add-on. **Firefox removes it, with its settings, every time it closes.**

1. Open `about:debugging#/runtime/this-firefox`.
2. Press **Load Temporary Add-on…** and choose the `.xpi` file.
3. Pin the icon from the extensions menu (the puzzle piece).

**Keep your settings.** Before you close Firefox press **Export** in the panel. After loading the add-on again, press **Import**. A choice fixed on a tab has to be set again.

**Update.** Load the new `.xpi` in the same way.

## Firefox Developer Edition, Nightly, ESR

These editions can install unsigned add-ons permanently. The setting applies to every add-on, so install only files that you trust.

1. Type `about:config` in the address bar, press Enter and accept the warning.
2. Search for `xpinstall.signatures.required`. If it says **true**, press the switch on the right so that it says **false**.
3. Open `about:addons`, press the gear, choose **Install Add-on From File…** and select the `.xpi`.

**Update.** Install the new `.xpi` over the old one. Your settings stay.

## Safari

Not supported, for two reasons:

- Sweet Spot needs the page's audio, and Safari does not deliver it for many streaming players. The [WebKit bug](https://bugs.webkit.org/show_bug.cgi?id=180696) is still open.
- Without a paid Apple developer account, Safari [removes such extensions](https://developer.apple.com/documentation/safariservices/running-your-safari-web-extension) after 24 hours or when it closes.

On a Mac, use Chrome or Firefox.

## Phones and tablets

Not supported.

## First steps

1. Open a page with audio, click the icon and press **Turn on**.
2. Choose your **Output device**.
3. If you have more than two speakers, [set the channel count](../README.md#set-the-channel-count) in the system.
4. The [guide](guide.md) explains every control.

## If something goes wrong

| Problem | Try |
|---|---|
| "Manifest file is missing" | Choose the folder that contains `manifest.json`, not the one above it or the zip |
| Firefox says the add-on "appears to be corrupt" or cannot be verified | You are using the normal install. Follow the [Firefox](#firefox) steps above |
| The panel opens but there is no sound | Reload the page, then see [Messages](guide.md#messages) |

## Remove it

Chromium browsers: press **Remove** on the card, then delete the folder. Firefox: remove it from `about:addons`, or just close Firefox if it was temporary.
