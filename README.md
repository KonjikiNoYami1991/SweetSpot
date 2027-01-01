<div align="center">

<h1><img src="docs/img/hero.en.svg" alt="Sweet Spot: any source, on any speakers or headphones"></h1>

[![Latest release](https://img.shields.io/github/v/release/KonjikiNoYami1991/SweetSpot?label=release&color=c2410c)](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)
[![Extension tests](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/extension.yml/badge.svg?branch=main)](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/extension.yml)
[![App tests](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/desktop.yml/badge.svg?branch=main)](https://github.com/KonjikiNoYami1991/SweetSpot/actions/workflows/desktop.yml)
[![Licence: GPL v3](https://img.shields.io/badge/licence-GPLv3-c2410c)](LICENSE)

**[Download](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)** · **[Install the extension](docs/install.md)** · **[Install the app](docs/desktop.md#install)** · **[Guide to every control](docs/guide.md)**

**English** · [Italiano](README.it.md)

</div>

Your music is stereo and you own a soundbar. Your film is in 5.1 and you own two speakers, or just headphones. Sweet Spot stands in between and fits one to the other: it spreads sound over the speakers you have, or folds it into fewer without losing the voices.

It comes in two forms with the same sound engine: a **browser extension** and an **app** for Windows, Linux and macOS.

<table>
<tr>
<td width="50%" align="center" valign="top"><img src="docs/desktop-main.png" alt="The desktop app turning stereo into 5.1, with a meter for each channel"></td>
<td width="50%" align="center" valign="top"><img src="docs/guide/en/panel.png" alt="The extension's panel turning stereo into 7.1"></td>
</tr>
<tr>
<td align="center"><b>The app:</b> every program on the computer</td>
<td align="center"><b>The extension:</b> the sites you choose</td>
</tr>
</table>

> [!NOTE]
> Sweet Spot is a young project. Before relying on it, see [what has been tested](#what-has-been-tested). These pages describe version 0.6.3 of the app and of the extension: if the [latest release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest) is still v0.6.0, a few things are [not there yet](#versions).

## Contents

**Start:** [App or extension?](#app-or-extension) · [Install](#install) · [Pick your output device](#pick-your-output-device) · [Set the channel count](#set-the-channel-count)<br>
**Know more:** [Features](#features) · [How it works](#how-it-works) · [Automatic start](#automatic-start) · [Coming from foobar2000](#coming-from-foobar2000) · [Privacy](#privacy)<br>
**Before you rely on it:** [Known limits](#known-limits) · [What has been tested](#what-has-been-tested) · [Versions](#versions)<br>
**Project:** [Documentation](#documentation) · [Development](#development) · [Licence](#licence)

## App or extension?

| | App | Extension |
|---|---|---|
| **Best for** | Films, concerts and music outside the browser | Streaming sites |
| **Works on** | Every program, and you choose which to include or leave out | Sites and tabs, each with its own rule and sound |
| **Runs on** | Windows 10 (2004) or later, Linux with PipeWire, macOS 14.2 or later | Chrome, Edge, Brave, Opera, Vivaldi, Firefox |
| **Original 5.1 from a site** | Only if the browser sends it | Yes, where the site allows it |
| **Added delay** | About 50 ms on a Windows test machine, [details](docs/desktop.md#delay) | Up to about 11 ms of processing |

You can keep both. In that case leave the browser out of the app, in its **Programs** tab, or that sound is processed twice.

## Install

### The app

| System | File in the [latest release](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest) | Good to know |
|---|---|---|
| Windows | `…_x64-setup.exe` | Not signed: choose **More info**, then **Run anyway** |
| macOS | `…_universal.dmg` | Not notarised: allow it in **Privacy & Security** |
| Debian, Ubuntu, Mint | `…_amd64.deb` | PipeWire 0.3.65 or later |
| Fedora, openSUSE | `….x86_64.rpm` | PipeWire 0.3.65 or later |
| Other Linux systems | `…_amd64.AppImage` | Make it executable first |

**[The app, step by step](docs/desktop.md#install)**

### The extension

| Browser | File | Does it stay installed? |
|---|---|---|
| Chrome, Edge, Brave, Opera, Vivaldi | `…-chrome.zip` | Yes |
| Firefox | `…-firefox.xpi` | **No.** Mozilla has not signed it yet, so Firefox removes it when it closes |
| Firefox Developer Edition, Nightly, ESR | `…-firefox.xpi` | Yes, after [changing one setting](docs/install.md#firefox-developer-edition-nightly-esr) |
| Safari | | Not supported, [here is why](docs/install.md#safari) |

**[The extension, step by step](docs/install.md)**

### The first minute

1. Play something and press **Turn on**.
2. Choose your **Output device** with the table below.
3. Watch the meters: **Source** is what arrives, **Output** is what your speakers get.
4. Press **A/B** to compare with the original at the same loudness.

## Pick your output device

| You have | Choose | You get |
|---|---|---|
| Stereo speakers | Stereo speakers | Adjustable downmix |
| Ordinary headphones | Headphones (virtual 7.1.4) | 7.1.4 rendered for two ears |
| A headset or driver that already makes 7.1 | Headset with its own 7.1 | Plain 7.1 or stereo, so the effect is not applied twice |
| Any set from 2.1 to 7.1 | The matching speaker profile | One signal per speaker |
| A soundbar | Soundbar (5.1 / 7.1) | 5.1 or 7.1; the bar adds height if it can |
| A device that accepts 10 or 12 PCM channels | 5.1.4 or 7.1.4 with height channels | Real height channels |

If the device takes fewer channels than the profile needs, the panel says so and the output adapts.

<p><img src="docs/img/layouts.en.svg" alt="Eight rooms seen from above, from 2.0 to 7.1.4, with the position and the name of each speaker"></p>

## Set the channel count

Browsers and programs can only send the channels that the system offers.

<details>
<summary><b>Windows</b></summary>

1. Press `Win+R`, type `mmsys.cpl` and press Enter.
2. In **Playback**, select your device, set it as default and choose **Configure**.
3. Pick 7.1 if it is offered, otherwise 5.1. If **Configure** is greyed out or lists only Stereo, Windows can send only stereo to that device.
4. Restart the browser.

With headphones, use one virtualiser only. Turn off Windows Sonic, Dolby Atmos or DTS when you use ours.

</details>

<details>
<summary><b>Linux</b></summary>

Firefox follows the device, so choosing its surround profile in your sound settings is enough. Chrome reads the **default** channel count of the audio server instead, and needs the change below.

PipeWire, in `~/.config/pipewire/pipewire-pulse.conf.d/surround.conf`:

```
pulse.properties = {
    pulse.default.position = [ FL FR FC LFE RL RR ]
}
```

Then run `systemctl --user restart pipewire-pulse` and restart the browser.

PulseAudio, in `~/.config/pulse/daemon.conf`:

```
default-sample-channels = 6
default-channel-map = front-left,front-right,front-center,lfe,rear-left,rear-right
```

Then run `pulseaudio -k` and restart the browser.

</details>

<details>
<summary><b>macOS</b></summary>

Open **Audio MIDI Setup**, select the device and use **Configure Speakers**.

</details>

## Features

**Sound**

- **Upmix that listens.** It fills whatever your speakers have and the source lacks: stereo to 5.1, 5.1 to 7.1 or 7.1.4. Each frequency is placed by level and phase: voices stay in front, ambience goes to the sides, rear and ceiling.
- **Downmix you control.** Channels are lined up before they are added, so nothing cancels. Front, centre, rear and subwoofer each have a level. Dialogue too quiet? Raise the centre.
- **Virtual 7.1.4 for any headphones.** Twelve speakers around and above you, rendered with ear measurements from the MIT Media Lab. No vendor software needed.
- **Constant volume.** Adverts and new videos no longer make you jump, while quiet scenes stay quiet.

**Control**

- **Profiles** for headphones, soundbars and speakers: stereo, 2.1, 3.0, 3.1, 4.0, 4.1, 5.0, 5.1, 7.1, 5.1.4 and 7.1.4.
- **Presets.** Five ready ones, plus your own. In the extension each site can have its own sound.
- **Rules.** Always on or always off, for a program in the app, for a site or a tab in the extension.
- **Calibration.** Level and delay for each speaker, set by ear.
- **Matrix.** A free grid for any routing you can think of.

**See and compare**

- **VU meters** on every channel, source and output, also in a separate window.
- **Honest A/B.** `Alt+Shift+B` switches to the original at the same loudness.
- **Channel test.** One channel at a time, to hear where it lands.
- **22 languages,** including right-to-left Arabic and Persian.

<p><img src="docs/guide/en/vu-meter.png" alt="VU meter window with two source channels and eight output channels"></p>

## How it works

<p><img src="docs/img/chain.en.svg" alt="The sound goes through source, mix, stereo width, subwoofer, rear delay, constant volume, volume, virtual room, calibration and limiter"></p>

Sweet Spot first listens for which channels really carry sound, because many programs send a 5.1 stream even for stereo music. Then it goes straight from that layout to yours, never through stereo. If the two already match, the channels are not remixed at all.

The [guide](docs/guide.md) explains every control along the way: what it does, its range, its starting value and when to change it.

## Automatic start

Until you say otherwise, the extension starts only when you turn it on. In its **Automatic** tab you can keep a site or a tab always on or always off, turn it on everywhere with a few exceptions, and give each site its own preset. The [guide](docs/guide.md#automatic) has the details, and explains [which permissions](docs/guide.md#permissions-for-automatic-start) this needs.

The app has a **Programs** tab instead, and can [start with the computer](docs/desktop.md#use-it).

## Coming from foobar2000

The panel follows foobar2000's channel components, so the names should feel familiar.

| foobar2000 | Sweet Spot |
|---|---|
| Channel Mixer: upmix, downmix, subwoofer, rear delay, stereo width | Main, Upmix, Downmix and Subwoofer tabs |
| FreeSurround: centre image, shift, depth, circular wrap, focus, separation | Sound field tab |
| Matrix Mixer: free routing, optional normalisation | Matrix tab |

All the code here is original. FreeSurround is GPL software: only its documented parameter names and ranges were used as a reference. This project is not affiliated with foobar2000.

## Privacy

Sound is processed on your computer and is never recorded or sent. There is no account, no telemetry and no update check: once installed, nothing here contacts a server. Settings stay in the browser or in [a file on your computer](docs/desktop.md#your-settings). What each browser permission is for is explained [here](docs/install.md#what-the-extension-asks-for).

## Known limits

These are about the extension. The app has [its own list](docs/desktop.md#known-limits).

- **Stereo sites stay stereo at the source.** YouTube does not list browsers among its 5.1 devices. Upmix simulates space; it cannot recover a mix that was never sent.
- **Direct access** keeps the original channels. It does not work when a site serves media from another domain without permission (CORS).
- **Firefox stops at 8 channels.** It accepts devices with 10 but plays nothing on them, so 5.1.4 and 7.1.4 become 7.1. Virtual 7.1.4 in headphones works.
- **Tab capture** is the fallback in Chrome only. Chrome delivers stereo at most, so it suits upmix, not a true downmix. It may interfere with full screen.
- **Delay.** The sound field upmix and the adaptive downmix add about 11 ms, never both. The other modes add none.
- **After turning off** direct access, reload the page to get the browser's own downmix back.

## What has been tested

This table is about the extension. The app has [its own](docs/desktop.md#what-has-been-tested).

| | Status |
|---|---|
| Chromium on Linux, test signals, virtual outputs from stereo to 7.1.4 | ✅ Tested |
| Firefox engine (Floorp 12.21, Gecko 162) on Linux, same signals, outputs from 2.1 to 7.1 | ✅ Tested |
| Mozilla's own Firefox 161 on Linux: a real page, in stereo and in headphones | ✅ Tested |
| PulseAudio | ✅ Tested |
| Stereo upmixed to 5.1 and the channel test on a real soundbar | 👤 Reported working by a user (0.4.0) |
| Edge, Brave, Opera, Vivaldi | ➖ Same package as Chrome, not tested one by one |
| PipeWire settings for Chrome | ➖ Taken from its source code, not run |
| Windows and macOS, by us | ❌ Not yet |
| Netflix and other protected services | ❌ Not yet |
| Other real headphones, speakers and soundbars | ❌ Not yet |
| Real 5.1 content on a real device | ❌ Not yet. It works in the [app](docs/desktop.md#what-has-been-tested), reported by a user |
| Translations | ❌ Not reviewed by native speakers |

## Versions

The [releases page](https://github.com/KonjikiNoYami1991/SweetSpot/releases) has every package. New in 0.6.3, since v0.6.0:

- App and extension now have the same version number, 0.6.3, written in the window under the name.
- The sound field upmix and the adaptive downmix add about 11 ms. In v0.6.0 they add 43.
- The app is faster overall, and shows its delay in the panel.
- In films the app has Jellyfin, mpv, VLC, MPC-HC, MPC-BE and other players [start the sound earlier](docs/desktop.md#lips-in-time), so that lips and voices match.
- **Audio delay**, 0 to 300 ms, in the app and in the extension.
- A **?** next to each technical control explains it, in all 22 languages.
- On Windows the app copes with [passthrough and exclusive mode](docs/desktop.md#passthrough-and-exclusive-mode), and you choose how.

## Documentation

| Page | What you find |
|---|---|
| [Install the extension](docs/install.md) | Each browser step by step, updates, permissions, problems |
| [The desktop app](docs/desktop.md) | Installation, programs, devices, delay, passthrough |
| [Guide to every control](docs/guide.md) | Each tab and slider, setups for your speakers, recipes, glossary |

Something missing or wrong? [Open an issue](https://github.com/KonjikiNoYami1991/SweetSpot/issues) and say your system, your browser or program, your output device and the line you read under the meters.

## Development

These steps are for the extension, which has no dependencies. In Chrome load the folder as it is; for Firefox run the build, which writes its own manifest. To build the app see [its page](docs/desktop.md#build-it).

```sh
node --test test/*.test.js       # audio engine, rules and guide tests
python3 test/firefox.py          # the packed extension in Firefox, recorded (Linux)
python3 tools/build-locales.py   # rebuild _locales/ from tools/lang/
python3 tools/build-zip.py       # create the Chrome zip and the Firefox xpi in dist/
python3 tools/build-art.py       # redraw the pictures in docs/img/
```

| Path | What it does |
|---|---|
| `lib/worklet.js` | Mixer, sound field, limiter and meters, in the audio thread |
| `lib/engine.js` | Audio graph, device routing, headphone rendering |
| `lib/hrir.js` | How a head hears each virtual speaker |
| `lib/defaults.js` | Settings, ranges, presets, profiles |
| `lib/rules.js`, `auto.js` | Automatic start: which choice wins, and the check on each page |
| `content.js` | Direct access to the page's audio |
| `background.js`, `offscreen.js` | Start, stop and tab capture (Chrome) |
| `ui/` | Panel, VU meter window, channel test |
| `lib/sound.js` | Own presets, site presets and calibration: what applies where |
| `docs/guide.md`, `docs/guide.it.md` | The guide. A test compares it with the real controls |
| `desktop/` | The [desktop app](docs/desktop.md) |
| `tools/lang/` | Translations, one string per line |

## Licence

Copyright (C) 2026 SweetSpot contributors.

Sweet Spot is free software: you can redistribute it and modify it under the terms of the [GNU General Public License, version 3](LICENSE). It comes without any warranty. The virtual speakers use the [KEMAR head responses](https://sound.media.mit.edu/resources/KEMAR.html) measured by Bill Gardner and Keith Martin, MIT Media Lab, 1994, provided without usage restrictions. The extension bundles no other third-party material; the libraries of the desktop app are listed in `desktop/Cargo.lock`.
