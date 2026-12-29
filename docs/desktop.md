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
| Needs | Installation, and a virtual cable on Windows | Only the browser |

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

You need Windows 10 version 2004 or later, and a virtual cable. Windows lets a program listen to an output but not silence it, so programs must play to an output you do not hear.

1. Install [VB-CABLE](https://vb-audio.com/Cable/) and restart. VB-CABLE is made by VB-Audio (www.vb-cable.com). VB-CABLE is a donationware, all participations are welcome.
2. Run the Sweet Spot installer. **It is not signed**, so Windows shows *Windows protected your PC*: choose **More info**, then **Run anyway**.
3. For surround sources, open `mmsys.cpl`, select **CABLE Input**, press **Configure** and choose 7.1 or 5.1. Do the same for your speakers.
4. Press **Turn on**. The app makes the cable the default output and plays on the device you were using.

No cable? A real output you do not use, such as an unused optical or HDMI one, can take its place: choose it in **Pick up from**.

If the app stops unexpectedly, the cable stays the default output and you hear nothing. Open the app again: it puts your output back.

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
| **Pick up from** (Windows, macOS) | The output programs play to. *Automatic* finds the cable |
| **Start with the computer** | Opens the app hidden, with the sound as you left it |
| **Programs > Other programs** | What happens to programs without a choice of their own |
| **Programs > the list** | *Always on* or *Always off* for one program. It takes effect while it plays |

- **To process one program only,** set *Other programs* to *Always off* and that program to *Always on*.
- **On Windows some programs change output only when they start again.** If your choice has no effect, restart the program.
- **Each device remembers its profile.** Plug in the headphones and their profile comes back.
- **Closing the window** leaves the sound on. Use **Quit** in the icon near the clock to stop. If your Linux desktop has no such icons, open the app again to get the window back.
- **`Alt+Shift+B`** compares with the original from any program on Windows and macOS.

## Known limits

- **Delay.** The sound field upmix adds about 43 ms, plus the device's own buffers. For games or calls exclude the program, or choose another upmix mode.
- **Dolby Atmos and DTS:X streams** are not decoded. Players must send plain channels (PCM), so turn off passthrough.
- **Protected services** such as Netflix may stay silent on Windows and macOS. Not tested yet: exclude the program if it happens.
- **Exclusive mode** on Windows skips the app. Turn it off in the player.
- **Choosing programs on Windows** uses the same undocumented function as the system's own volume mixer. A Windows update could break it, and the app then tells you.

## What has been tested

| | Status |
|---|---|
| Sound engine | Compared with the extension's on 160 random settings: same samples |
| Linux, PipeWire with simulated devices from stereo to 5.1.4: include and exclude programs, change device, turn off | Tested, on every change |
| Windows, with two virtual cables: sides, levels, volume, choosing programs | Tested on GitHub's machines. Not on a real PC yet |
| macOS 26, with a virtual device: levels, choosing programs | Tested on GitHub's machines. Not on a real Mac yet |
| Packages for Windows, macOS and Linux (AppImage) | Installed and opened |
| Sources with more than two channels on Windows and macOS | Not tested yet |
| Real headphones, speakers and soundbars | Not tested yet |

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
