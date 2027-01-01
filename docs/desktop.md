<div align="center">

<p><img src="../icons/128.png" width="72" alt="Sweet Spot icon"></p>

# Sweet Spot for the desktop

**English** · [Italiano](desktop.it.md) · [← README](../README.md)

</div>

The same sound engine as the browser extension, for everything the computer plays: players, games, calls, browsers. You choose which programs go through it.

<p align="center"><img src="desktop-main.png" width="420" alt="The app's window with meters, profile, preset and output device"> <img src="desktop-programs.png" width="420" alt="The Programs tab: each program follows the general rule, or is always on or always off"></p>

> [!NOTE]
> This page describes app 0.6.3. It is young and mostly tested with simulated devices: see [what has been tested](#what-has-been-tested). The app in release v0.6.0, which called itself 0.1.0, has a longer delay, does not show it, and has no **Passthrough** choice, **Audio delay** or **Lips in time**.

**Contents:** [App or extension?](#app-or-extension) · [Install](#install) · [Use it](#use-it) · [Delay](#delay) · [Lips in time](#lips-in-time) · [Passthrough and exclusive mode](#passthrough-and-exclusive-mode) · [Messages](#messages) · [Solve a problem](#solve-a-problem) · [Your settings](#your-settings) · [Known limits](#known-limits) · [What has been tested](#what-has-been-tested) · [Build it](#build-it)

## App or extension?

| | App | Extension |
|---|---|---|
| Works on | Every program | Sites, one tab at a time |
| Choose | Programs | Sites and tabs |
| Channels | Up to 12 (7.1.4) on Linux and macOS, as many as the device offers on Windows | Up to 12 in Chromium, 8 in Firefox |
| Real 5.1 from streaming sites | Only if the browser sends it | Yes, where the site allows it |
| Needs | Installation | Only the browser |

You can keep both. **In the app's Programs tab, set the browser to Always off if the extension works there**, or its sound is processed twice.

## Install

Download the package for your system from the [releases page](https://github.com/KonjikiNoYami1991/SweetSpot/releases).

### Linux

You need PipeWire 0.3.65 or later with WirePlumber, the standard on current desktop distributions. Systems that still run PulseAudio are not supported.

| Package | For |
|---|---|
| `.deb` | Debian 12, Ubuntu 24.04 and later, Mint 22 |
| `.rpm` | Fedora, openSUSE |
| `.AppImage` | Any other. Make it executable, then open it |

From a terminal, in the folder of the download:

```sh
sudo apt install ./Sweet.Spot_*_amd64.deb        # Debian, Ubuntu, Mint
sudo dnf install ./Sweet.Spot-*.x86_64.rpm       # Fedora
chmod +x Sweet.Spot_*_amd64.AppImage && ./Sweet.Spot_*_amd64.AppImage
```

Press **Turn on**. A device called *Sweet Spot* appears and becomes the system's output. When you turn the app off or close it, your previous output comes back.

### Windows

You need Windows 10 version 2004 or later. No driver and no virtual cable.

1. Run the installer. **It is not signed**, so Windows shows *Windows protected your PC*: choose **More info**, then **Run anyway**.
2. Choose **for anyone using this computer** or **just for me**. With an administrator account Windows asks for permission first; without one, the app is installed just for you. Each user keeps their own settings either way. If the app was already installed the other way, the installer moves it: one copy stays, with your settings.
3. For surround, open `mmsys.cpl`, select your speakers, press **Configure** and choose 5.1 or 7.1. Programs send only the channels you set there.
4. Press **Turn on**.

<details>
<summary><b>Silent installation, and removal from a shared computer</b></summary>

`/S` installs silently, with `/AllUsers` or `/CurrentUser` to choose. Before removing an app installed for everyone, close it in the other users' sessions too.

</details>

**What happens to the programs.** While the app is on, each program plays 80 dB lower, too low to hear, and the app plays its sound at full level. When you turn the app off, close it, or it stops unexpectedly, the programs get their volume back. If the computer is switched off with the app on, Windows runs the app once at the next login to do the same. If a program ever stays silent, open Sweet Spot.

**5.1 films on stereo headphones.** Programs see a stereo device and send stereo. To get all the channels they need to play to a surround output: a real one you do not use, such as a free HDMI output, or a virtual cable such as [VB-CABLE](https://vb-audio.com/Cable/). Set it to 5.1 or 7.1 in `mmsys.cpl` and choose it in **Pick up from**. This is optional.

### macOS

You need macOS 14.2 or later. No driver is needed.

1. Open the `.dmg` and drag Sweet Spot to Applications.
2. **The app is not notarised by Apple**, so macOS blocks it the first time. Open **System Settings > Privacy & Security** and press **Open Anyway**.
3. Press **Turn on** and allow the recording of system audio. Sweet Spot uses the sound only to process and play it: nothing is saved or sent.

If you refused by mistake, allow it in **System Settings > Privacy & Security > Screen & System Audio Recording**.

With a stereo output, programs already send stereo. To receive real 5.1 or 7.1 install [BlackHole](https://github.com/ExistentialAudio/BlackHole), make it the system's output, and choose your headphones or speakers in **Play on**.

## Use it

The panel is the extension's own, so the [guide to every control](guide.md) applies. These parts are different. The first four are at the bottom of the **Main** tab. The **?** next to a name explains it.

| Control | What it does |
|---|---|
| **Play on** | The device that plays the result. *As the system* follows the one you had |
| **Pick up from** (Windows, macOS) | The output programs play to. *Automatic* suits almost everyone: on Windows it picks up each program by itself |
| **Passthrough** (Windows) | What to do when a player wants the device all for itself, see [below](#passthrough-and-exclusive-mode) |
| **Start with the computer** | Opens the app hidden, with the sound as you left it |
| **Programs > Other programs** | What happens to programs without a choice of their own |
| **Programs > the list** | *Always on* or *Always off* for one program. It takes effect while it plays |
| **Programs > Lips in time** | Lets video players start the sound earlier, see [below](#lips-in-time) |

- **To process one program only,** set *Other programs* to *Always off* and that program to *Always on*.
- **If you chose an output in Pick up from on Windows,** some programs follow your choice only when they start again.
- **A program missing from the list** appears after it has played something. A ♪ marks the ones playing now.
- **Each device remembers its profile.** Plug in the headphones and their profile comes back. A device never seen before starts from its number of channels: two give *Stereo speakers*, six *5.1 speakers*.
- **Closing the window** leaves the sound on. Use **Quit** in the icon near the clock to stop. If your Linux desktop has no such icons, open the app again to get the window back.
- **`Alt+Shift+B`** compares with the original from any program on Windows and macOS.

## Delay

Sound that goes through the app arrives a little later. The panel shows how much, live, between **Source** and **Output** (*Delay NN ms*). It is an estimate, good to about 10 ms.

| On a Windows test machine with a virtual device | v0.6.0 | Now |
|---|---|---|
| Nothing to mix | 98 ms | 42 to 51 ms |
| Sound field upmix | 131 ms | 48 to 62 ms |
| An excluded program | | **0 ms** |

Most of it is Windows handing over and taking back the sound, and cannot be removed. Outputs that only work in steps of 10 ms need more: 72 to 84 ms on the same machine. Linux and macOS have not been measured this way.

**Games and calls.** Exclude them in the **Programs** tab: they get no added delay at all.

**Films and concerts.** The app makes up for it with the help of the player, see [Lips in time](#lips-in-time).

**Later on purpose.** If you hear the words before the lips move, raise **Audio delay** in the **Main** tab, 0 to 300 ms. Players do not make up for it.

**A few milliseconds less.** Upmix **Surround** and Downmix **Standard** avoid the 11 ms of the finer modes.

## Lips in time

The app cannot play a sound before it arrives, but a video player has the whole file and can send its sound earlier. Sweet Spot tells it how much, and keeps telling it if the delay changes. This happens only while a video plays. Music, and programs you excluded, are left alone.

**On Linux** there is nothing to set: Sweet Spot reports its delay to the system, and players that keep sound and picture together read it there.

**On Windows and macOS** open the **Programs** tab, find **Lips in time** and press **Connect** next to your player. The button appears for the players found on the computer. **Disconnect** puts everything back.

| Player | How | Tested |
|---|---|---|
| Jellyfin's desktop app | **Connect**, with Jellyfin closed | ✅ 2.1.0-pre2 and Jellyfin Media Player 1.12.0 on Windows. macOS: not tried |
| mpv, mpv.net | **Connect**, then open the player again | ✅ mpv on Windows. mpv.net, and mpv on macOS: not tried |
| VLC | **Connect**, with VLC closed | ✅ Windows. macOS: not tried |
| MPC-HC, the player of the K-Lite packs | **Connect** | ✅ Windows |
| MPC-BE | **Connect** | ✅ Windows |
| SMPlayer, with mpv inside | **Connect** | ✅ Windows |
| Players on Linux | By themselves | ✅ The delay reaches the system. mpv and the others not checked one by one |
| IINA (macOS) | By hand: `audio-delay` among the extra mpv options in its advanced settings | ❌ Not tried |
| Kodi | By hand: [*Audio offset*](https://kodi.wiki/view/Audio_and_Subtitle_Settings) during a film, then *Set as default for all videos*. Here it is the other way round: choose *Ahead by*, a positive value | ❌ Not tried |
| Plex HTPC, PotPlayer and others with a sound delay setting | By hand, with a negative value | ❌ Not tried |
| Browsers, Windows *Media Player*, streaming apps | No way to send sound earlier is known to us | |

"Tested" means the real player on GitHub's Windows machines, with a simulated sound device: the player does start its sound earlier by the delay Sweet Spot reports. On a real PC, a user reports an almost negligible delay with Jellyfin. The others have not been judged by eye and ear yet.

**Fine tuning**, in the same place, is for your ear: if lips and voices still do not match, move it in steps of 5 ms, from -100 to +100. Positive values bring the sound earlier. It starts from 0.

**By hand.** Use the number you read in the panel, as a negative value. For players based on mpv, **For the video player** in the same place gives the line ready to copy, such as `audio-delay=-0.05` for 50 ms. Remove it when you stop using Sweet Spot, and do not use it together with **Connect**.

## Passthrough and exclusive mode

This is about Windows. With **passthrough** a player sends the compressed sound straight to the soundbar or receiver. With **exclusive mode** a program takes the device all for itself. Either way that sound skips the app and cannot be processed. Passthrough does this even in a player whose exclusive mode is off.

Under **Passthrough** in the **Main** tab you choose what happens:

| Choice | What happens | Good to know |
|---|---|---|
| **Let it through untouched** | Sweet Spot says so, waits, and starts again by itself when the device is free | The soundbar decodes by itself, Atmos and DTS:X included if it can |
| **Try to process it** | While Sweet Spot is on, Windows refuses exclusive mode on that output, so players fall back to plain channels, if they can | mpv and Jellyfin are made to. Others may show an error or stay silent. Height channels of Atmos and DTS:X are lost |

The setting of Windows goes back to what it was when you change your mind or close the app.

**The sure way** is to turn both off in the player and have it send all its channels. In [Jellyfin's desktop app](https://github.com/jellyfin/jellyfin-desktop/blob/master/resources/settings/settings_description.json), for example:

| Setting | Value |
|---|---|
| Every *Passthrough* | Off |
| *Exclusive* | Off |
| *Device Type* | *Basic* |
| *Channels* | *5.1* or *7.1* |

To forbid it to every program, open `mmsys.cpl`, then your speakers' **Properties > Advanced**, and clear **Allow applications to take exclusive control of this device**.

## Messages

The line under the meters. The ones shared with the extension are in the [guide](guide.md#messages).

| Message | What to do |
|---|---|
| On: the sound of the computer goes through Sweet Spot. | Nothing, all is well |
| Off: the computer sounds as usual. | Press **Turn on** |
| This device accepts …, so the output is … | Set the device to 5.1 or 7.1 in the system, or choose a smaller profile |
| No sound arrives. In System Settings, Privacy & Security, allow Sweet Spot to record system audio. | macOS only: do that, see [macOS](#macos) |
| Passthrough or exclusive mode: the sound of a program goes straight to the device, untouched. … | Nothing, or [change what happens](#passthrough-and-exclusive-mode) |
| A program still has the device for itself. … | Stop its playback and start it again |
| No output device found. | Connect one, or look for it in the system's sound settings |
| The system's audio does not answer: … | On Linux check that PipeWire and WirePlumber are running. Otherwise open the app again |
| The output of a program could not be changed: … | Close that program and open it again |

## Solve a problem

| Problem | Try |
|---|---|
| A program is silent on Windows after the app closed badly | Open Sweet Spot: it gives the programs their volume back |
| **Output** stays at 2.0 with surround speakers | On Windows, `mmsys.cpl` > your speakers > **Configure**. On Linux, the device's surround profile. On macOS, **Audio MIDI Setup** |
| A 5.1 film shows **Source** 2.0 | The player sends stereo. Ask it for 5.1, and turn off passthrough |
| The browser sounds echoey | The extension works there too: set the browser to *Always off* in **Programs** |
| A protected film is silent | Set that program to *Always off* |
| Games or calls feel late | Exclude them, see [Delay](#delay) |
| In films the voices come after the lips | [Lips in time](#lips-in-time) |
| The window does not come back | Click the icon near the clock, or open the app again |

More about the sound itself in the [guide](guide.md#solve-a-problem).

## Your settings

The app keeps them in `settings.json`, in this folder:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.konjikinoyami1991.sweetspot` |
| Linux | `~/.config/io.github.konjikinoyami1991.sweetspot` |
| macOS | `~/Library/Application Support/io.github.konjikinoyami1991.sweetspot` |

- **Backup.** Close the app and copy the file. It holds everything, programs and devices included.
- **Between the app and the extension.** **Export** in one and **Import** in the other carries sound, presets and calibration. Devices and programs stay behind.
- **Privacy.** Once installed, the app contacts no server. On Windows the installer may download [Microsoft's WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), which draws the window, if the system lacks it.

## Known limits

- **Dolby Atmos and DTS:X streams** are not decoded. Players must send plain channels (PCM), so turn off passthrough.
- **Protected services** such as Netflix may stay silent on Windows and macOS. Not tested yet: exclude the program if it happens.
- **On Windows the first moment of a program** is not processed: the app steps in when it hears something, then stays.
- **A program that starts others** (a game launcher, for example) is processed together with them on Windows. If you leave one of those out, the launcher is left out too.
- **Recording on Windows.** Programs that only record the computer's sound are left alone. A program that records *another program* hears it 80 dB lower while Sweet Spot is on.
- **Pick up from on Windows** uses functions Microsoft does not document, as other audio programs do. A Windows update could break them.

## What has been tested

| | Status |
|---|---|
| Sound engine | ✅ Compared with the extension's on 160 random settings: same samples |
| Linux, PipeWire with simulated devices from stereo to 5.1.4: include and exclude programs, change device, turn off | ✅ Tested, on every change |
| Windows without a cable: levels, 5.1, volume mixer, choosing programs, volumes given back after a crash or a shutdown, waiting while a program holds the device in exclusive mode, refusing it on request, added delay | ✅ Tested on GitHub's machines with simulated devices, on every change |
| Windows PC with a real soundbar, 5.1: channel test, stereo from YouTube to 5.1, real 5.1 files in foobar2000 and a film with 5.1 AC3 sound in Jellyfin's desktop app (passthrough off), recognised at once | 👤 Works, reported by a user |
| Real video players on Windows starting their sound earlier | See [Lips in time](#lips-in-time) |
| Windows installer: for one user, for all, from one to the other, update, removal | ✅ Tested on GitHub's machines, on every change |
| Windows with *Pick up from* | ✅ Same |
| macOS 26, with a virtual device: levels, choosing programs | ✅ Tested on GitHub's machines. Not on a real Mac yet |
| Packages for Windows, macOS and Linux (AppImage) | ✅ Installed and opened |
| Sources with more than two channels on macOS | ❌ Not tested yet |
| Real headphones, and real devices on Linux and macOS | ❌ Not tested yet |

## Build it

You need Rust and Node.js. On Linux also `libpipewire-0.3-dev`, `clang` and `libwebkit2gtk-4.1-dev`.

```sh
cd desktop
cargo test --release                      # the engine, compared with the extension's sample by sample
python3 test/linux.py                     # whole path on fake devices (after cargo build --release --examples)
cd app && mkdir -p web && npx @tauri-apps/cli@2 build
```

| Path | What it does |
|---|---|
| `desktop/core` | The sound engine |
| `desktop/sys` | PipeWire, Core Audio and WASAPI |
| `desktop/app` | Window, tray icon, packages. The panel comes from `ui/` |
