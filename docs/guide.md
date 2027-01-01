<div align="center">

<p><img src="../icons/128.png" width="72" alt="Sweet Spot icon"></p>

# Sweet Spot guide

Every section of the panel and every control in it.

**English** · [Italiano](guide.it.md) · [← README](../README.md)

</div>

This guide describes version 0.6.3 of the app and of the extension. You find your version in the panel, under the name. Names, ranges and starting values are the ones you see in the panel. The **?** next to a name gives a short version of what you read here. v0.6.0 has neither those nor **Audio delay**, and where you read *about 11 ms* here it takes 43.

> [!TIP]
> In a hurry? Go to the [setup for your speakers](#setups-step-by-step), the [recipes](#recipes) or [solve a problem](#solve-a-problem). Everything else can wait.

The [desktop app](desktop.md) has the same panel. What differs there:

| In the extension | In the app |
|---|---|
| [Automatic](#automatic) tab, with sites and tabs | **Programs** tab, with [programs](desktop.md#use-it) |
| **Audio access** | **Play on**, **Pick up from**, **Passthrough** and **Start with the computer**, [explained here](desktop.md#use-it) |
| A preset for each site | The sound is the same for every program |

## Contents

**First steps:** [Start here](#start-here) · [The path of the sound](#the-path-of-the-sound) · [The panel at a glance](#the-panel-at-a-glance) · [Setups, step by step](#setups-step-by-step)<br>
**Choose:** [Output device](#output-device) · [Presets](#presets) · [Automatic](#automatic)<br>
**The sound:** [Main](#main) · [Constant volume](#constant-volume) · [Upmix](#upmix) · [Sound field](#sound-field) · [Downmix](#downmix) · [Subwoofer](#subwoofer) · [Matrix](#matrix)<br>
**Check and compare:** [A/B comparison](#ab-comparison) · [VU meter window](#vu-meter-window) · [Channel test](#channel-test) · [Speaker calibration](#speaker-calibration)<br>
**Look up:** [Bottom row](#bottom-row) · [Messages](#messages) · [Solve a problem](#solve-a-problem) · [Recipes](#recipes) · [Glossary](#glossary)

## Start here

1. Play something, open the panel and press **Turn on**.
2. Choose your **Output device**.
3. Look at **Source** and **Output**. They tell you which tabs matter.

| Source and output | What happens | Tabs that matter |
|---|---|---|
| Fewer channels than the output: mono, stereo, 3.0, 4.0, even 5.1 on a 7.1 or 7.1.4 output, or on virtual 7.1.4 headphones | Upmix | Upmix, Sound field, Subwoofer |
| More channels than the output | Downmix | Downmix, and Subwoofer if the output has one |
| Same channels on both sides | The channels are not remixed | Main, Subwoofer |
| Any, with **Matrix Mixer** selected | Your own grid | Matrix |

**Reading the numbers.** Most levels are multipliers, not decibels:

| Value | 0 | 0.25 | 0.5 | 0.71 | 1 | 1.41 | 2 |
|---|---|---|---|---|---|---|---|
| Level | silent | -12 dB | -6 dB | -3 dB | unchanged | +3 dB | +6 dB |

Changes are heard at once and saved automatically.

- **Double-click a slider** to put it back to its starting value. Emptying the number beside it does the same.
- **Type a number** for a precise value. One outside the range is brought back to the nearest limit.
- **From the keyboard,** the left and right arrows move between tabs, and between the values of a slider.

<div align="right"><a href="#contents">↑ Contents</a></div>

## The path of the sound

<p><img src="img/chain.en.svg" alt="Ten steps: source, mix, stereo width, subwoofer, rear delay, constant volume, volume, virtual room, calibration, limiter"></p>

Knowing the order answers many questions:

- **Each step works on what the one before hands over.** That is why **Volume** does not undo **Constant volume**, and why the **Limiter** has the last word.
- **The output meters read after Volume.** They do not show calibration and limiter.
- **Presets touch steps 2 to 5,** and the limiter. Your own presets also store **Volume**.
- **A/B replaces steps 2 to 8** with the original, then calibration and limiter act as usual.
- **With Matrix Mixer** the grid does the mixing and steps 3 to 5 are skipped.
- **Audio delay** acts at step 9, with calibration, so it also applies to the original in **A/B**. It is the same for all presets and sites.

<div align="right"><a href="#contents">↑ Contents</a></div>

## The panel at a glance

<p><img src="guide/en/panel.png" width="440" alt="The whole panel while a stereo source is upmixed to 7.1"></p>

| Part | What it does |
|---|---|
| **VU meter ⧉** | Opens the meters in [their own window](#vu-meter-window) |
| **A/B** | Switches to the original sound at the same loudness, see [A/B comparison](#ab-comparison) |
| **Turn on / Turn off** | Starts or stops processing in this tab. It also clears a fixed choice for the tab, see [Automatic](#automatic) |
| **Source** | Channels that arrive from the page, with one meter each |
| **Output** | Channels sent to the device, with one meter each. With headphones it reads `7.1.4 → 2.0` and the meters show the twelve virtual speakers |
| Word in the middle | What is happening: **Upmix**, **Downmix**, **Matrix Mixer**, or **=** when nothing is remixed. With **Constant volume** on, the gain in use appears below it |
| Line below | The current state or a warning, see [Messages](#messages) |

**Channel names**

| Name | Speaker | Name | Speaker |
|---|---|---|---|
| L, FL | Front left | R, FR | Front right |
| C, FC | Centre | LFE | Subwoofer channel |
| SL | Side left | SR | Side right |
| BL | Back left | BR | Back right |
| TFL | Top front left | TFR | Top front right |
| TBL | Top back left | TBR | Top back right |

In 5.1 the two surround speakers are SL and SR, even if they stand behind you. In 4.0 they are BL and BR.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Setups, step by step

Pick yours and stop when it sounds right. Before the ones with more than two speakers, [set the channel count](../README.md#set-the-channel-count) in the system.

### Two speakers

1. **Output device:** Stereo speakers.
2. Play a 5.1 film. The word in the middle should be **Downmix**. If it says **=**, the site or program is already sending stereo.
3. Voices too quiet: **Downmix > Centre (dialogue)** to 1, then 1.2.
4. Speakers with good bass: **Downmix > Subwoofer (LFE)** to 0.5.

### Headphones

1. Turn off any other virtual surround: Windows Sonic, Dolby Atmos, DTS, or the headset's own.
2. **Output device:** Headphones (virtual 7.1.4). **Output** should read `7.1.4 → 2.0`.
3. Press **A/B** a few times on music you know.
4. Too much room around the music: **Upmix > Height volume** to 0.2 and **Rear volume** to 0.5. For films leave them as they are.

### 5.1 or 7.1 speakers

1. **Output device:** 5.1 or 7.1 speakers. Check that **Output** shows the same number.
2. Open **Channel test** and press each button. If the wrong speaker answers, fix the cables or the system's settings first.
3. Scroll down and [calibrate](#speaker-calibration).
4. Play stereo music. If the rears are shy, raise **Sound field > Depth** to 1.5.
5. Small speakers: **Subwoofer > Bass redirection** on, **Crossover frequency** 100 to 120.

### A soundbar

1. **Output device:** Soundbar (5.1 / 7.1). If **Output** stays at 2.0, the system sees only stereo on that connection.
2. Choose the soundbar's plainest sound mode, if it has one. Its own upmix and ours would add up.
3. Run the **Channel test**. A bar without rear speakers plays SL and SR as well as it can.
4. Use **Calibration** for the levels only, if the bar already corrects distances.

### 2.1, 3.0, 3.1, 4.1 or 5.0

1. Set the system to 5.1, even if some speakers are not there.
2. **Output device:** the matching profile.
3. No subwoofer: raise **Downmix > Subwoofer (LFE)** to 0.5 to keep the bass effects.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Output device

<p><img src="img/layouts.en.svg" alt="Eight rooms seen from above, from 2.0 to 7.1.4, with the position and the name of each speaker"></p>

This tells Sweet Spot what to send. If the device takes fewer channels, the output drops to the next layout and the panel says so.

| Profile | Sends | Choose it for |
|---|---|---|
| **Stereo speakers** | 2.0 | Two speakers, or anything that accepts only stereo. This is the starting choice |
| **Headphones (virtual 7.1.4)** | 2.0, rendered from a virtual 7.1.4 room | Ordinary headphones |
| **Headset with its own 7.1** | 7.1, else 5.1, else 2.0 | A headset or driver that does its own surround |
| **2.1 speakers** | 2.1, else 2.0 | Two speakers and a subwoofer |
| **3.0 speakers** | 3.0, else 2.0 | Left, centre and right |
| **3.1 speakers** | 3.1, else 2.0 | A soundbar with centre and subwoofer, but no rears |
| **4.0 speakers** | 4.0, else 2.0 | Four speakers, no centre or subwoofer |
| **4.1 speakers** | 4.1, else 4.0 or 2.0 | Four speakers and a subwoofer |
| **5.0 speakers** | 5.0, else 2.0 | A 5.1 system without the subwoofer |
| **5.1 speakers** | 5.1, else 2.0 | A 5.1 system |
| **7.1 speakers** | 7.1, else 5.1, else 2.0 | A 7.1 system |
| **Soundbar (5.1 / 7.1)** | 7.1, else 5.1, else 2.0 | A soundbar. Unlike **7.1 speakers**, it does not warn you at 5.1 |
| **5.1.4 with height channels** | 5.1.4, else 7.1, 5.1 or 2.0 | A device that accepts 10 separate channels. Firefox stops at 7.1 |
| **7.1.4 with height channels** | 7.1.4, else 5.1.4, 7.1, 5.1 or 2.0 | A device that accepts 12 separate channels. Firefox stops at 7.1 |

**About 2.1, 3.0, 3.1, 4.1 and 5.0.** Browsers have no dependable way to send these layouts, so Sweet Spot opens a 5.1 stream and leaves the missing speakers silent. Set the system to 5.1, even if some speakers are not there. What they would have played is not simply dropped:

| Missing | Where its sound goes |
|---|---|
| Centre | Left and right, at the **Centre (dialogue)** level |
| Surround | Left and right, at the **Rear** level |
| Subwoofer | Left and right, at the **Subwoofer (LFE)** level. It starts at 0, so raise it to keep the bass effects |

These levels are in the [Downmix](#downmix) tab. If your 2.1 set has a single stereo plug, choose **Stereo speakers**: the set splits the bass by itself.

Sources with 3 channels are read as 3.0 and sources with 5 as 5.0, which is how the common formats use them.

**About virtual 7.1.4.** Twelve virtual speakers stand around your head: front at 30°, sides at 100°, back at 145°, four above you, plus centre and subwoofer. How a head hears each one comes from [measurements by the MIT Media Lab](https://sound.media.mit.edu/resources/KEMAR.html). Set **Height volume** to 0 if you prefer nothing above. Stereo is upmixed to them first, so the Upmix, Sound field and Subwoofer tabs all work with headphones. The Downmix levels for front, centre and rear have no effect there, because every channel has its own virtual speaker.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Presets

A preset sets the sound in one step. It leaves your device, volume, audio delay, mixer, audio access and matrix alone. Every other control goes to its starting value, except the ones listed here.

| Preset | What it changes | Good for |
|---|---|---|
| **Standard** | Nothing: all starting values | A neutral base |
| **Clear dialogue** | Upmix: Centre volume 1. Sound field: Centre image 1. Downmix: Centre 1.2, Rear 0.5 | Speech that gets lost |
| **Movie** | Sound field: Centre image 1, Depth 1.3. Downmix: Subwoofer 0.5. Subwoofer: Upmixed volume 0.7 | Films and series |
| **Music** | Upmix: Rear volume 0.6. Sound field: Centre image 0.3, Circular wrap 110. Downmix: Rear 0.6 | A wide front stage |
| **Night** | Upmix: Rear volume 0.4. Sound field: Centre image 1. Downmix: Centre 1.3, Rear 0.4. Subwoofer: Volume 0.3, Upmixed volume 0 | Low volume, sleeping neighbours |

**Your own presets.** Set the sound you like, press **＋** next to the list, type a name (up to 40 characters) and press **Save**. Your presets come first in the list. They also store volume, mixer and matrix, but not the device, the audio access, the audio delay, constant volume or the calibration. To update one, choose it, change what you want and save it again with the same name. **✕** deletes the chosen one: what you hear does not change, and sites that used it go back to the general sound.

**A preset for each site.** In the [Automatic](#automatic) tab choose **Preset on this site**. From then on the panel tells you that the site has its own sound, and every change you make there stays there. An asterisk in the list of sites means that you changed something after choosing the preset.

The name becomes **Custom** as soon as you change something. Presets do not change what you hear while **Matrix Mixer** is selected.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Main

<p><img src="guide/en/main.png" width="440" alt="Main tab"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Volume** | -24 to 12 dB | 0 | Final level of all channels | The upmix or downmix is louder or quieter than you want |
| **Stereo width** | 0 to 2 | 1 | Spreads the front left and right. 0 makes them identical, 2 exaggerates the difference | The front feels narrow (try 1.2 to 1.5) or too spread |
| **Limiter (prevents clipping)** | on, off | on | Lowers peaks for an instant when they would distort | Leave it on. Turn it off only if you keep levels low and want untouched peaks |
| **Audio delay** | 0 to 300 ms | 0 | Makes all the sound arrive later. It cannot make it arrive earlier | You hear the words before the lips move |
| **Constant volume** | on, off | off | Keeps programmes at a similar loudness (see [below](#constant-volume)) | Adverts or new videos make you jump |
| **Target loudness** | -30 to -14 LUFS | -20 | The loudness to aim for. Higher is louder | Everything is too soft or too loud with **Constant volume** on |
| **Maximum boost** | 0 to 12 dB | 6 | How much quiet programmes can be raised. At 0 loud ones are only lowered | Quiet videos stay quiet, or their background noise grows |
| **Mixer** | Channel Mixer, Matrix Mixer | Channel Mixer | Channel Mixer uses the Upmix, Sound field, Downmix and Subwoofer tabs. Matrix Mixer ignores them, and Stereo width too, and uses only the grid | You need a routing the normal controls cannot give |
| **Audio access** | Automatic, Direct, Tab capture | Automatic | How the sound is taken from the page (Chrome only, see below) | A site stays silent or refuses |

**Work on all sites, embedded players included** is a browser permission, not a sound setting. Turn it on if a video comes from another site's player, or if you want automatic start everywhere.

**Audio access in detail**

| Option | Channels | Notes |
|---|---|---|
| **Automatic** | Best available | Tries Direct first, then Tab capture |
| **Direct** | All the original ones | Refused if the site serves its media from another domain without permission |
| **Tab capture** | Stereo at most | Works on more sites, but has no real 5.1 to downmix. Needs a click each time |

Firefox has only direct access, so this row is not shown there.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Constant volume

It measures loudness the way broadcasters do (ITU-R BS.1770) and moves the volume slowly towards the target.

- **A loud advert** comes down within about two seconds.
- **A quiet scene** inside a film stays quiet, unless it lasts more than about 8 seconds.
- **A new video** is measured afresh, so the level settles quickly.
- **Boosts stop before the peaks clip,** so they do not trigger the limiter.

It works together with the other controls. **Automatic normalisation** and the presets act first and set the balance between channels; this evens out the result; then your **Volume** is applied, so a change of volume is not undone. The setting is shared by all sites and presets.

<div align="right"><a href="#contents">↑ Contents</a></div>

## A/B comparison

Louder almost always seems better. **A/B** plays the original sound at the same loudness, so you judge the effect and not the volume. Press it again to go back.

- **Keyboard:** `Alt+Shift+B`. If the tab is off, it turns Sweet Spot on. To change the keys, use **Manage Extension Shortcuts** in the gear menu of `about:addons` in Firefox, or `chrome://extensions/shortcuts` in Chrome.
- **What you compare with:** the source as it is, or a plain standard downmix if it has more channels than your speakers.
- **Give it a few seconds** of sound after you start or change something, because both loudnesses are measured while you listen.
- If the original cannot be raised that far without distorting, both sounds are lowered for a while. That is normal.
- Speaker calibration applies to both sides. The badge on the icon shows **A/B** while you hear the original.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Upmix

Fills the speakers that the source has no channel for. What the source does have is left as it is. It works on any source with fewer channels than the output, see [what is made from what](#what-is-made-from-what).

<p><img src="guide/en/upmix.png" width="440" alt="Upmix tab"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Mode** | Off, Copy, Surround, Sound field | Sound field | How the extra channels are made (see below) | You want a different character, or no upmix |
| **Centre volume** | 0 to 2 | 0.7 | Level of the centre made from what left and right share | Voices are too quiet or too loud |
| **Rear volume** | 0 to 2 | 0.8 | Level of the sides and rears | The surround is too shy, or distracts you |
| **Front in rear** | 0 to 1 | 0.2 | Adds some of the front to the surround channels | The rears sound thin or hollow |
| **Rear in front** | 0 to 1 | 0 | Adds the generated surround back to the front | You want a fuller front |
| **Invert rear phase** | on, off | off | Flips the right surround channel | The rears sound stuck in one point, or bass disappears behind you |
| **Height volume** | 0 to 1 | 0.5 | Level of the four ceiling channels | The ceiling is too present or too faint |
| **Rear delay** | 0 to 40 ms | 0 | Makes the surround arrive later | The rears pull your attention away from the front. Try 10 to 20 ms |

**Modes**

| Mode | How it sounds |
|---|---|
| **Off** | Each channel plays only on its own speaker |
| **Copy** | The same stereo from front and rear, plus a centre. Fills a room evenly |
| **Surround** | The rears get what differs between left and right: ambience and reverb |
| **Sound field** | Each frequency is placed on its own, by level and phase. The most precise mode. It adds about 11 ms |

**Which controls each mode uses**

| Control | Copy | Surround | Sound field |
|---|---|---|---|
| Centre volume | ✓ | ✓ | use Centre image |
| Rear volume | ✓ | ✓ | ✓ |
| Front in rear | | ✓ | |
| Rear in front | ✓ | ✓ | |
| Invert rear phase | ✓ | ✓ | |
| Height volume | ✓ | ✓ | ✓ |
| Rear delay | ✓ | ✓ | ✓ |

Two details:

- **Height volume** needs headphones with virtual 7.1.4, or the **5.1.4** or **7.1.4 with height channels** profile on a real output with 10 or 12 channels. Firefox has it with headphones only.
- **Rear volume** acts on surround that Sweet Spot makes, not on the surround of a 5.1 source. **Rear delay** acts on both.

### What is made from what

| The source lacks | It comes from |
|---|---|
| Centre (stereo, 4.0) | What front left and right have in common |
| Surround (mono, stereo, 3.0) | The ambience between front left and right. A 3.0 source keeps its own centre |
| The second pair of surrounds (4.0, 5.0, 5.1 on 7.1) | The pair that is there: what its two channels share goes behind you, what sits in one of them stays at that side, ambience goes to both pairs |
| Ceiling channels | Front ambience for the front of the ceiling, surround ambience for the back. Direct sounds such as voices stay down |
| Subwoofer | Bass of the main channels, at **Upmixed volume** in the Subwoofer tab |

Mono stays in the centre: it has no ambience to spread. Added pairs get slightly different timing at each frequency, so that the ear hears a space and not the same sound twice.

**How the source is recognised.** Many programs send a 5.1 or 7.1 stream whatever they play. Sweet Spot listens for which channels carry sound. New channels count at once. After a pause, stereo is recognised in about 0.3 seconds, without a pause in about one. Dropping from 7.1 or height channels to 5.1 takes one to three seconds. 3.0 and 4.0 inside a larger stream take 4 to 10 seconds, because a 5.1 film often leaves its surrounds silent for a while. The change is a short crossfade.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Sound field

Fine control of the **Sound field** mode. These controls do nothing in the other modes. They act on what is made from the front left and right channels, so not on a 5.1 source.

Think of a square room seen from above, with you in the middle. Each sound gets a place in it, and these controls move that place.

<p><img src="img/sound-field.en.svg" alt="Six small rooms, one for each control: centre image, front and back shift, depth, circular wrap, focus, separation"></p>

<p><img src="guide/en/sound-field.png" width="440" alt="Sound field tab"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Centre image** | 0 to 1 | 0.7 | How much of the middle goes to the real centre speaker. At 0 it stays between left and right | Raise it for speech, lower it for a wider musical stage |
| **Front / back shift** | -1 to 1 | 0 | Moves the whole scene. Negative goes behind you, positive goes to the front | The rears are nearly silent (try -0.2) or too busy (try 0.2) |
| **Depth** | 0 to 5 | 1 | How far the sound stretches towards the rear. At 0 everything stays in front | You want more from the back speakers. Try 1.5 to 2 |
| **Circular wrap** | 0 to 360° | 90 | How far the front stage bends around you. 90 leaves it as it is, less narrows it, more pulls its edges to the sides | You want to sit inside the music. Try 110 to 150 |
| **Focus** | -1 to 1 | 0 | Positive pulls sounds towards the speakers and the front. Negative blends them into the room, with much more surround | Raise it for precision, lower it for atmosphere. Small steps are enough |
| **Front separation** | 0 to 2 | 1 | Left to right spread of the front. At 0 it all goes to the middle | The front stage is too narrow or too wide |
| **Rear separation** | 0 to 2 | 1 | Left to right spread of the surround | The rears sound like one speaker, or too far apart |

On 7.1 systems the two **back** speakers share the ambience with the sides. Raise **Depth** to bring more behind you.

On 4.0 there is no centre speaker, so **Centre image** has no effect.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Downmix

Folds a source into fewer channels. Only channels without a speaker of their own are folded, from the real source straight to the real output, never through stereo.

<p><img src="guide/en/downmix.png" width="440" alt="Downmix tab"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Mode** | Adaptive, Standard | Adaptive | How channels are added together (see below) | You want no added delay, or the plain sum |
| **Front** | 0 to 2 | 1 | Level of the original front left and right | Music and effects cover the voices: lower it a little |
| **Centre (dialogue)** | 0 to 2 | 0.71 | Level of the centre, where film dialogue usually is | Voices are too quiet. Try 1 to 1.3 |
| **Rear** | 0 to 2 | 0.71 | Level of the surround channels | Ambience covers the voices, or you want more of it |
| **Subwoofer (LFE)** | 0 to 2 | 0 | Level of the bass effects channel | Your speakers handle deep bass. Try 0.5, less on small ones |
| **Invert rear phase** | on, off | off | Flips the surround before adding it to the front | The mix sounds hollow, or something disappears |
| **Automatic normalisation** | on, off | on | Lowers the whole mix so that the sum cannot exceed full level | The result is too quiet and you accept some limiting |

**Modes**

| Mode | What it does |
|---|---|
| **Adaptive** | Works on each frequency. Sounds that two channels share are lined up before they are added, so nothing cancels, and their level is kept, so nothing piles up. Unrelated sounds are added as in Standard. It adds about 11 ms |
| **Standard** | The fixed sum, as in broadcasting. No delay. Shared sounds can grow by up to 6 dB, or vanish if one channel is inverted |

The starting levels are those of [ITU-R BS.775](https://www.itu.int/rec/R-REC-BS.775-4-202212-I/en): centre and surround at -3 dB. The adaptive mode is our own code.

With the starting values and normalisation on, 5.1 to stereo comes out about 7.7 dB lower. That is the price of never overloading. If you turn it off, keep the **Limiter** on.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Subwoofer

Works when the output has a subwoofer channel: 5.1, 7.1, 5.1.4, 7.1.4 and virtual headphones. It has no effect on stereo or 4.0.

<p><img src="guide/en/subwoofer.png" width="440" alt="Subwoofer tab"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Use subwoofer** | on, off | on | Sends bass to the subwoofer channel. When off, that channel goes to the front speakers at the **Subwoofer (LFE)** level of the Downmix tab | You have no subwoofer. Raise that level too: at its starting value of 0 the bass effects are lost |
| **Volume** | 0 to 2 | 1 | Level of the source's own bass effects, and of redirected bass | Films boom, or lack weight |
| **Upmixed volume** | 0 to 2 | 0.5 | Level of the bass created from a stereo source | Music needs more or less bass from the subwoofer |
| **Bass redirection** | on, off | off | Moves the low bass of all speakers to the subwoofer | Your speakers are small |
| **Crossover frequency** | 40 to 200 Hz | 90 | Bass below this goes to the subwoofer, for both upmixed and redirected bass | 80 to 100 suits most systems, 120 to 150 very small speakers |
| **Leave satellites intact** | on, off | off | With redirection on, the speakers keep their bass as well | You want bass from both |

While **Bass redirection** is on, it replaces **Upmixed volume**.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Matrix

A free routing grid. It works only with **Mixer** set to **Matrix Mixer** in the Main tab.

<p><img src="guide/en/matrix.png" width="440" alt="Matrix tab with rows for outputs and columns for source channels"></p>

| Control | Range | Start | What it does | Change it when |
|---|---|---|---|---|
| **Each cell** | -2 to 2 | 1 on the diagonal, 0 elsewhere | How much of the source channel (column) goes to the output (row). Negative values flip the phase | You want a custom route |
| **Automatic normalisation** | on, off | on | Lowers everything if a row could exceed full level | The result is too quiet |

- **Example: 5.1 to stereo.** In row FL set FL 1, FC 0.71, SL 0.71. In row FR set FR 1, FC 0.71, SR 0.71.
- **Example: swap left and right.** In row FL set FL 0, FR 1. In row FR set FL 1, FR 0.
- Rows for speakers your output lacks are ignored. TFL, TFR, TBL and TBR appear only with the 5.1.4, 7.1.4 and headphones profiles.
- A stereo source has only the FL and FR columns.
- **Volume** and **Limiter** still work. Upmix, Sound field, Downmix, Subwoofer and Stereo width do not.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Automatic

Decides where Sweet Spot starts by itself. Until you change something here, it starts only when you turn it on.

<p><img src="guide/en/automatic.png" width="440" alt="Automatic tab with three saved sites"></p>

| Control | Choices | Start | What it does |
|---|---|---|---|
| **This site** | Follow the rules, Always on, Always off | Follow the rules | Remembers a choice for the current site and its subdomains |
| **Preset on this site** | Same as elsewhere, or any preset | Same as elsewhere | Gives the current site its own sound, see [Presets](#presets). It does not start Sweet Spot by itself: combine it with **This site** |
| **This tab** | Follow the rules, Always on, Always off | Follow the rules | Fixes this tab, even when you reload or change site |
| **Other sites** | Only when I turn it on, Always on | Only when I turn it on | What to do where nothing is saved |
| **Saved sites** | Follow the rules, Always on, Always off | Empty list | Type a name such as `example.com` and press **Add**. A site's own preset appears below its name. **✕** removes the site and its preset |
| **Allow access** | | Shown when needed | Gives the browser permission that automatic start needs |

**Who wins:** this tab, then the main button on the current site, then the saved site, then **Other sites**. If both `youtube.com` and `music.youtube.com` are saved, the more specific one counts.

**To exclude a few sites:** set **Other sites** to **Always on**, then save the exceptions as **Always off**.

**How long it lasts:** saved sites stay until you remove them. A choice for the tab lasts until you close it. Firefox also keeps it when it restores your session; Chrome forgets it when the browser closes. A Firefox add-on loaded as temporary loses all its settings when Firefox closes, so use **Export** first.

Automatic start always uses direct access, because tab capture needs a click.

### Permissions for automatic start

Starting without a click needs access to the site. The browser asks when you choose, and only for what is needed:

| You choose | The browser asks for |
|---|---|
| A site **Always on** | That site |
| This tab, or other sites, **Always on** | All sites |
| Anything **Always off** | Nothing |
| A player embedded from another domain | All sites, with the switch at the bottom of the [Main](#main) tab |

If you refused, **Allow access** asks again.

<div align="right"><a href="#contents">↑ Contents</a></div>

## VU meter window

The panel closes when you click elsewhere. This window stays open and follows the tab you opened it from.

<p><img src="guide/en/vu-meter.png" width="640" alt="VU meter window with two source and eight output channels"></p>

| Element | Meaning |
|---|---|
| Bar | Average level, with the timing of a VU meter (300 ms) |
| Line | Highest peak, held for 1.5 seconds. It turns red at full level |
| Number on top | That peak in dBFS. `–` means below -60 |
| Colours | Green up to -18, yellow from -18 to -6, red above |

Output is measured after **Volume** and before the **Limiter**. A red line there means that the limiter is working: lower **Volume** if it happens often.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Channel test

Plays noise on one channel of a 5.1 source, through your current settings. Press a button again to stop.

<p><img src="guide/en/channel-test.png" width="440" alt="Channel test with the centre playing"></p>

- The line at the top shows the route, for example `5.1 → 7.1`. It appears when you press the first button. The first number is always 5.1, because the test creates its own 5.1 source.
- On a 7.1 output, SL and SR also play on the back speakers, unless the upmix **Mode** is **Off**.
- On a stereo output, **LFE** is silent at the starting values. Raise **Subwoofer (LFE)** in the Downmix tab to hear it.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Speaker calibration

In the lower half of the channel test page. It makes up for speakers that are closer, farther or weaker than the others.

<p><img src="guide/en/calibration.png" width="440" alt="Calibration of a 5.1 set, with the side left speaker playing"></p>

| Control | Range | Start | What it does |
|---|---|---|---|
| **Speaker name** | | | Plays noise on that real speaker only. Press again to stop |
| **Level** | -12 to 6 dB | 0 | Raises or lowers that speaker |
| **Delay** | 0 to 30 ms | 0 | Makes that speaker play later |
| **Play all in turn** | on, off | off | Moves to the next speaker every second and a half |
| **Reset calibration** | | | Puts this device's levels and delays back to 0 |

1. Choose your **Output device** in the panel, then sit where you usually listen.
2. Press **Play all in turn** and adjust each **Level** until all speakers seem equally loud. Lowering the loud ones is safer than raising the weak ones.
3. Measure the distances. The farthest speaker stays at 0 ms; add 3 ms to the others for every metre they are closer.

| Closer than the farthest by | 0.5 m | 1 m | 1.5 m | 2 m | 3 m |
|---|---|---|---|---|---|
| **Delay** to set | 1.5 ms | 3 ms | 4.5 ms | 6 ms | 9 ms |

**Example:** front speakers at 3 m, rears at 1.5 m. The rears are 1.5 m closer, so give them 4.5 ms.

The calibration is saved for each **Output device** profile and does not change with presets or sites. Two devices that use the same profile share it. The **Rear delay** in the Upmix tab is a matter of taste and is added to it. If your soundbar or receiver already corrects distances, do not correct them twice.

<div align="right"><a href="#contents">↑ Contents</a></div>

## Bottom row

| Button | What it does |
|---|---|
| **Reset** | Puts every sound control back to its starting value, volume, mixer, matrix and constant volume included. On a site with its own preset, it only drops the changes made there. It keeps your device, language, presets, saved sites and calibration |
| **Import** | Loads a file made with Export. It replaces the current settings. Presets, sites and calibration are replaced too, if the file has them. Files from older versions work |
| **Export** | Saves settings, presets, sites and calibration to `sweet-spot.json`. In the app it leaves out devices and programs |
| **Channel test** | Opens the [channel test](#channel-test) |
| Language | 22 languages. **Auto** follows the browser |

<div align="right"><a href="#contents">↑ Contents</a></div>

## Messages

| Message | What to do |
|---|---|
| Off on this tab. | Press **Turn on** |
| Direct access: original channels. | Nothing, all is well |
| Comparing: original sound at the same loudness. Press A/B again to go back. | Press **A/B** when you have heard enough |
| Tab capture: Chrome gives stereo at most. | Nothing, but expect no real 5.1 |
| Source and output have the same channels: nothing to mix. | Nothing. Choose another device profile if you expected more channels |
| Ready: it starts when this page plays sound. | Start playback |
| Always off here, by your choice. | Change it in the **Automatic** tab, or press **Turn on** |
| Click once on the page to start the audio. | The browser wants a click before it allows sound |
| The browser sees … on this device, so the output is … | Set the channel count in the system, see the [README](../README.md#set-the-channel-count) |
| This device already takes … If your headset makes its own 7.1, choose that profile to avoid doubling the effect. | Choose **Headset with its own 7.1** if yours does. Otherwise ignore it |
| No usable audio here. Start playback and try again. If it still fails, the site blocks access to its audio. | Start the video first. If it still fails in Chrome, choose **Tab capture** |
| This page doesn't allow direct access. Choose Automatic or Tab capture. | Change **Audio access** in the Main tab |
| No sound is arriving. If you hear nothing, reload the page and choose Tab capture. | Chrome only. Do what it says; the choice is in the Main tab |
| No sound is arriving: the site may block audio processing. Turn off and reload the page. | Firefox only. Save the site as **Always off** if it happens every time |
| This page can't be processed. | Browser pages and add-on stores are off limits |
| This file is not a valid settings file. | Choose a file made with **Export** |

<div align="right"><a href="#contents">↑ Contents</a></div>

## Solve a problem

| You hear or see | Likely reason | Try |
|---|---|---|
| Nothing at all | The site or the browser blocks the sound | Read the line under the meters and look it up in [Messages](#messages) |
| An echo, or too much of everything | The sound is processed twice | Leave the browser out of the app, or turn the extension off. Turn off other virtual surround |
| Only the front speakers play | The system offers only stereo | Look at **Output**. If it says 2.0, [set the channel count](../README.md#set-the-channel-count) |
| The rears are very faint | In stereo only the ambience goes there | Sound field: **Depth** 1.5 to 2. Upmix: **Rear volume** 1 |
| Voices get lost | Centre too low in the mix | To stereo: **Centre (dialogue)** 1.2. To 5.1 or more: **Centre image** 1 |
| Everything is quieter than before | **Automatic normalisation** leaves room for the sum | Raise **Volume**, with the **Limiter** on |
| Harsh or pumping sound | Level too high | Lower **Volume** until the lines on the output meters stop turning red |
| The subwoofer is silent | No subwoofer channel in the output, or no bass sent to it | Check for **LFE** in **Output**, then **Use subwoofer** and **Upmixed volume** |
| The ceiling is silent | The device or the browser takes no height channels | You need the 5.1.4 or 7.1.4 profile, 10 or 12 channels and not Firefox, or headphones |
| Lips and voices out of step | Processing takes time | Upmix **Surround**, Downmix **Standard**. In the app see [Lips in time](desktop.md#lips-in-time) |
| A control changes nothing | It belongs to another mode | See [which tabs matter](#start-here), and check that **Mixer** is on Channel Mixer |
| In Firefox everything is back to the start | A temporary add-on loses its settings | [Export before closing](install.md#firefox) |

<div align="right"><a href="#contents">↑ Contents</a></div>

## Recipes

Starting points to adjust by ear.

| You want | Try |
|---|---|
| Clear voices, stereo speakers, 5.1 film | Preset **Clear dialogue**, or Downmix: Centre 1.2, Rear 0.5 |
| More from the rears with stereo music | Sound field: Depth 1.5 to 2. Upmix: Rear volume 1 |
| Voices that stay in front | Sound field: Centre image 1, Front / back shift 0.1 |
| The same music all over the room | Upmix: Mode **Copy** |
| Tighter bass on small speakers | Subwoofer: Bass redirection on, Crossover frequency 120 |
| Less delay between picture and sound | Upmix: Mode **Surround**. Downmix: Mode **Standard**. Both avoid the 11 ms |
| Late evening | Preset **Night**, with **Constant volume** on |
| Films one way, music another | Give each site its own preset in the Automatic tab |
| A 3.1 soundbar | Device **3.1 speakers**, system set to 5.1 |

<div align="right"><a href="#contents">↑ Contents</a></div>

## Glossary

| Word | Meaning |
|---|---|
| **2.0, 5.1, 7.1.4** | Speakers around you, then subwoofers, then speakers above. 7.1.4 is seven, one and four |
| **Ambience** | What differs between left and right: room, reverb, applause, rain |
| **Channel** | One separate signal, usually meant for one speaker |
| **Clipping** | Distortion from a signal that goes past full level |
| **Crossover** | The frequency where the subwoofer takes over from the speakers |
| **dB, dBFS** | Decibels measure level. In dBFS, 0 is the loudest a digital signal can be |
| **Downmix** | Folding many channels into fewer |
| **HRTF** | How head and ears change a sound according to where it comes from. It makes virtual speakers possible |
| **LFE** | Low-frequency effects: the channel for deep bass, the ".1" |
| **LUFS** | Loudness as people hear it, averaged over time |
| **Passthrough** | The player sends the compressed sound as it is, and the soundbar or receiver decodes it. Sweet Spot cannot process it |
| **PCM** | Plain, uncompressed sound. What Sweet Spot works on |
| **Phase** | The timing of a wave. Two equal sounds in opposite phase cancel out |
| **Satellites** | The speakers that are not the subwoofer |
| **Upmix** | Making more channels than the source has |

<div align="right"><a href="#contents">↑ Contents</a></div>
