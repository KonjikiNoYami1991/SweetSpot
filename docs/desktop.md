<div align="center">

<img src="../icons/128.png" width="72" alt="Sweet Spot icon">

# Sweet Spot for the desktop

**English** · [Italiano](desktop.it.md) · [← README](../README.md)

</div>

The same sound engine as the browser extension, for everything the computer plays: players, games, calls, browsers. You choose which programs go through it.

<p align="center"><img src="desktop-main.png" width="420" alt="The app's window with meters, profile, preset and output device"> <img src="desktop-programs.png" width="420" alt="The Programs tab: each program follows the general rule, or is always on or always off"></p>

> [!NOTE]
> This is a first version, tested with simulated devices. See [what has been tested](#what-has-been-tested).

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

Press **Turn on**. A device called *Sweet Spot* appears and becomes the system's output. When you turn the app off or close it, your previous output comes back.

### Windows

You need Windows 10 version 2004 or later. No driver and no virtual cable.

1. Run the installer. **It is not signed**, so Windows shows *Windows protected your PC*: choose **More info**, then **Run anyway**.
2. Choose **for anyone using this computer** or **just for me**. With an administrator account Windows asks for permission first; without one, the app is installed just for you. Each user keeps their own settings either way. If the app was already installed the other way, the installer moves it: one copy stays, with your settings.
3. For surround, open `mmsys.cpl`, select your speakers, press **Configure** and choose 5.1 or 7.1. Programs send only the channels you set there.
4. Press **Turn on**.

For scripts: `/S` installs silently, with `/AllUsers` or `/CurrentUser` to choose. Before removing an app installed for everyone, close it in the other users' sessions too.

While the app is on, each program plays 80 dB lower, too low to hear, and the app plays its sound at full level. When you turn the app off, close it, or it stops unexpectedly, the programs get their volume back. If the computer is switched off with the app on, Windows runs the app once at the next login to do the same. If a program ever stays silent, open Sweet Spot.

**5.1 films on stereo headphones.** Programs see a stereo device and send stereo. To get all the channels they need to play to a surround output: a real one you do not use, such as a free HDMI output, or a virtual cable such as [VB-CABLE](https://vb-audio.com/Cable/). Set it to 5.1 or 7.1 in `mmsys.cpl` and choose it in **Pick up from**. This is optional.

### macOS

You need macOS 14.2 or later. No driver is needed.

1. Open the `.dmg` and drag Sweet Spot to Applications.
2. **The app is not notarised by Apple**, so macOS blocks it the first time. Open **System Settings > Privacy & Security** and press **Open Anyway**.
3. Press **Turn on** and allow the recording of system audio. Sweet Spot uses the sound only to process and play it: nothing is saved or sent.

If you refused by mistake, allow it in **System Settings > Privacy & Security > Screen & System Audio Recording**.

With a stereo output, programs already send stereo. To receive real 5.1 or 7.1 install [BlackHole](https://github.com/ExistentialAudio/BlackHole), make it the system's output, and choose your headphones or speakers in **Play on**.

## Use it

The panel is the extension's own, so the [guide to every control](guide.md) applies. These parts are different.

| Control | What it does |
|---|---|
| **Play on** | The device that plays the result. *As the system* follows the one you had |
| **Pick up from** (Windows, macOS) | The output programs play to. *Automatic* suits almost everyone: on Windows it picks up each program by itself |
| **Start with the computer** | Opens the app hidden, with the sound as you left it |
| **Programs > Other programs** | What happens to programs without a choice of their own |
| **Programs > the list** | *Always on* or *Always off* for one program. It takes effect while it plays |

- **To process one program only,** set *Other programs* to *Always off* and that program to *Always on*.
- **If you chose an output in Pick up from on Windows,** some programs follow your choice only when they start again.
- **Each device remembers its profile.** Plug in the headphones and their profile comes back.
- **Closing the window** leaves the sound on. Use **Quit** in the icon near the clock to stop. If your Linux desktop has no such icons, open the app again to get the window back.
- **`Alt+Shift+B`** compares with the original from any program on Windows and macOS.

## Known limits

- **Delay.** The sound field upmix and the adaptive downmix add about 43 ms, plus some hundredths of a second for picking up and playing. For games or calls exclude the program, or choose another mode in the Upmix and Downmix tabs.
- **Dolby Atmos and DTS:X streams** are not decoded. Players must send plain channels (PCM), so turn off passthrough.
- **Protected services** such as Netflix may stay silent on Windows and macOS. Not tested yet: exclude the program if it happens.
- **Exclusive mode and passthrough** on Windows skip the app, and there is no way to process that sound: the player has the device all for itself. Passthrough does this by itself, even in a player whose exclusive mode is off. Sweet Spot says so, waits, and starts again by itself when the device is free. Turn both off in the player and have it send all its channels. In [Jellyfin's desktop app](https://github.com/jellyfin/jellyfin-desktop/blob/master/resources/settings/settings_description.json), for example: every *Passthrough* and *Exclusive* off, *Device Type* on *Basic*, *Channels* on *5.1* or *7.1*. To forbid it to every program, open `mmsys.cpl`, then your speakers' **Properties > Advanced**, and clear **Allow applications to take exclusive control of this device**.
- **On Windows the first moment of a program** is not processed: the app steps in when it hears something, then stays.
- **A program that starts others** (a game launcher, for example) is processed together with them on Windows. If you leave one of those out, the launcher is left out too.
- **Recording on Windows.** Programs that only record the computer's sound are left alone. A program that records *another program* hears it 80 dB lower while Sweet Spot is on.
- **Pick up from on Windows** uses functions Microsoft does not document, as other audio programs do. A Windows update could break them.

## What has been tested

| | Status |
|---|---|
| Sound engine | Compared with the extension's on 160 random settings: same samples |
| Linux, PipeWire with simulated devices from stereo to 5.1.4: include and exclude programs, change device, turn off | Tested, on every change |
| Windows without a cable: levels, 5.1, volume mixer, choosing programs, volumes given back after a crash or a shutdown, waiting while a program holds the device in exclusive mode | Tested on GitHub's machines with simulated devices, on every change |
| Windows PC with a real soundbar, 5.1: channel test, stereo from YouTube to 5.1, real 5.1 files in foobar2000 and a film with 5.1 AC3 sound in Jellyfin's desktop app (passthrough off), recognised at once | Works, reported by a user |
| Windows installer: for one user, for all, from one to the other, update, removal | Tested on GitHub's machines, on every change |
| Windows with *Pick up from* | Same |
| macOS 26, with a virtual device: levels, choosing programs | Tested on GitHub's machines. Not on a real Mac yet |
| Packages for Windows, macOS and Linux (AppImage) | Installed and opened |
| Sources with more than two channels on macOS | Not tested yet |
| Real headphones, and real devices on Linux and macOS | Not tested yet |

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
