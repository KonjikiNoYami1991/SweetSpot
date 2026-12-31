<div align="center">

<img src="icons/128.png" width="96" alt="Sweet Spot icon">

# Sweet Spot

**Any source on any speakers, from mono to 7.1.4, in the browser and in every program.**

Adjustable downmix, real upmix, virtual 7.1.4 for headphones and a VU meter on every channel.

**[Download](https://github.com/KonjikiNoYami1991/SweetSpot/releases/latest)** · **[Install the extension](docs/install.md)** · **[Desktop app](docs/desktop.md)** · **[Guide to every control](docs/guide.md)**

**English** · [Italiano](README.it.md)

</div>

<table>
<tr>
<td width="50%"><img src="docs/panel-upmix.png" alt="Panel upmixing a stereo source to 7.1, with the sound field controls"></td>
<td width="50%"><img src="docs/panel-downmix.png" alt="Panel downmixing a 5.1 source to stereo, with a level for each group of channels"></td>
</tr>
<tr>
<td align="center">Stereo source, 7.1 output</td>
<td align="center">5.1 source, stereo output</td>
</tr>
</table>

> [!NOTE]
> Version 0.6.1 is a prototype. See [what has been tested](#what-has-been-tested) before relying on it.

> [!TIP]
> **New: Sweet Spot is also an app for Linux, Windows and macOS.** It works on all the sound of the computer, and you choose which programs to include or leave out. [Read about the desktop app](docs/desktop.md). This page is about the browser extension.

## Contents

- [Features](#features)
- [Install](#install)
- [Pick your output device](#pick-your-output-device)
- [Set the channel count](#set-the-channel-count)
- [Automatic start and exclusions](#automatic-start-and-exclusions)
- [Controls](#controls)
- [Known limits](#known-limits)
- [What has been tested](#what-has-been-tested)
- [Development](#development)
- [Licence](#licence)

## Features

- **Downmix you control.** Channels are lined up before they are added, so nothing cancels. Set the level of front, centre, rear and subwoofer when 5.1 or 7.1 becomes stereo. Raise the centre when dialogue is too quiet.
- **Upmix that listens.** It fills whatever your speakers have and the source lacks: stereo to 5.1, 5.1 to 7.1 or 7.1.4, 3.0, 4.0. Each frequency is placed by level and phase: voices stay in front, ambience goes to the sides, rear and ceiling.
- **Virtual 7.1.4 for any headphones.** Twelve speakers around and above you, rendered with ear measurements from the MIT Media Lab. No vendor software needed.
- **Profiles for every device.** Headphones, soundbars, stereo, 2.1, 3.0, 3.1, 4.0, 4.1, 5.0, 5.1, 7.1, 5.1.4 and 7.1.4.
- **Your own presets.** Save them by name and give each site its own sound.
- **Honest A/B comparison.** Switch to the original at the same loudness with `Alt+Shift+B`.
- **Constant volume.** Adverts and new videos no longer make you jump, while quiet scenes stay quiet.
- **Speaker calibration.** Level and delay for each speaker, set by ear.
- **Starts where you want.** Keep a site or a tab always on or always off.
- **VU meters.** One per channel, for source and output, also in a separate window.
- **Channel test.** Play one channel at a time and hear where it lands.
- **22 languages,** including right-to-left Arabic and Persian.

![VU meter window with two source channels and eight output channels](docs/vu-meter.png)

## Install

| Browser | How |
|---|---|
| Chrome, Edge, Brave, Opera, Vivaldi | One zip for all, loaded as an unpacked extension. It stays installed |
| Firefox | Temporary load only: **Firefox removes it when it closes**, because the package is not signed by Mozilla yet |
| Firefox Developer Edition, Nightly, ESR | Permanent install after setting `xpinstall.signatures.required` to `false` in `about:config` ([how](docs/install.md#firefox-developer-edition-nightly-esr)) |
| Safari | Not supported, [here is why](docs/install.md#safari) |

**[Step-by-step instructions for each browser](docs/install.md)**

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

## Set the channel count

The browser can only send the channels that the system offers.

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

## Automatic start and exclusions

Open the **Automatic** tab in the panel. Until you change something there, Sweet Spot starts only when you turn it on.

| Choice | What it does |
|---|---|
| This site | Always on or always off here, subdomains included. `music.youtube.com` can differ from `youtube.com` |
| This tab | Always on or always off in this tab, whatever site it shows |
| Other sites | What happens everywhere else. Choose **Always on** and mark the exceptions **Always off** |
| Saved sites | The full list. Add, change or remove a site without visiting it |

- **Order.** This tab, then the main button on the current site, then saved sites, then other sites. Pressing the main button clears the choice for this tab.
- **How long a tab choice lasts.** Until you close the tab. Firefox also keeps it when it restores your session after a restart. Chrome forgets it when the browser closes, so use a saved site for something permanent.
- **Permission.** Starting without a click needs access to the site. The browser asks for the sites you mark, or for all sites if you choose **Always on** for a tab or for other sites. Marking a site **Always off** needs none.
- **Embedded players** on another domain need access to all sites.
- **Direct access only.** Tab capture needs a click, so it never starts by itself.

Each site can also have its own preset. Export and Import include sites, presets and calibration.

## Controls

The [guide](docs/guide.md) explains every control: what it does, its range, its starting value and when to change it.

The panel follows foobar2000's channel components, so the names should feel familiar.

| foobar2000 | Sweet Spot |
|---|---|
| Channel Mixer: upmix, downmix, subwoofer, rear delay, stereo width | Main, Upmix, Downmix and Subwoofer tabs |
| FreeSurround: centre image, shift, depth, circular wrap, focus, separation | Sound field tab |
| Matrix Mixer: free routing, optional normalisation | Matrix tab |

All the code here is original. FreeSurround is GPL software: only its documented parameter names and ranges were used as a reference. This project is not affiliated with foobar2000.

**Reading the meters.** The bar is the average level with VU timing (300 ms). The line is the peak, held for 1.5 seconds. The scale runs from -60 to 0 dBFS. Output is measured before the limiter and, with headphones, on the virtual speakers.

## Known limits

- **Stereo sites stay stereo at the source.** YouTube does not list browsers among its 5.1 devices. Upmix simulates space; it cannot recover a mix that was never sent.
- **Direct access** keeps the original channels. It does not work when a site serves media from another domain without permission (CORS).
- **Firefox stops at 8 channels.** It accepts devices with 10 but plays nothing on them, so 5.1.4 and 7.1.4 become 7.1. Virtual 7.1.4 in headphones works.
- **Tab capture** is the fallback in Chrome only. Chrome delivers stereo at most, so it suits upmix, not a true downmix. It may interfere with full screen.
- **Delay.** The sound field upmix and the adaptive downmix add about 11 ms, never both. The other modes add none.
- **After turning off** direct access, reload the page to get the browser's own downmix back.

## What has been tested

| | Status |
|---|---|
| Chromium on Linux, test signals, virtual outputs from stereo to 7.1.4 | Tested |
| Firefox engine (Floorp 12.21, Gecko 162) on Linux, same signals, outputs from 2.1 to 7.1 | Tested |
| Mozilla's own Firefox 161 on Linux: a real page, in stereo and in headphones | Tested |
| PulseAudio | Tested |
| PipeWire settings | Taken from its source code, not run |
| Windows, macOS | Not tested yet |
| Netflix and other protected services | Not tested yet |
| Stereo upmixed to 5.1 and the channel test on a real soundbar | Reported working by a user (0.4.0) |
| Edge, Brave, Opera, Vivaldi | Same package as Chrome, not tested one by one |
| Other real headphones, speakers and soundbars | Not tested yet |
| Real 5.1 content on a real device | Works in the [desktop app](docs/desktop.md#what-has-been-tested). Not tested yet with the extension |
| Translations | Not reviewed by native speakers |

## Development

No dependencies. In Chrome load the folder as it is; for Firefox run the build, which writes its own manifest.

```sh
node --test test/*.test.js       # audio engine, rules and guide tests
python3 test/firefox.py          # the packed extension in Firefox, recorded (Linux)
python3 tools/build-locales.py   # rebuild _locales/ from tools/lang/
python3 tools/build-zip.py       # create the Chrome zip and the Firefox xpi in dist/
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
