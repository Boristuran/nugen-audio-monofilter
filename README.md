<h1 align="center">Nugen Audio Monofilter - Bass Mono Collapse Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Nugen Audio Monofilter - bass management plugin, low frequency mono, stereo bass control, mix translation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nugen Audio Monofilter on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Launch the Installer</h2>

<p align="center">
  <a href="https://boristuran.github.io/nugen-audio-monofilter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Nugen Audio Monofilter

Nugen Audio Monofilter is a bass management plugin from Nugen Audio that folds low frequencies to mono below an adjustable crossover. It sits in the mix bus or mastering chain to keep sub content centered so tracks translate on club systems, phones, and single-speaker playback.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1024x768 | 1280x800 or higher |
| Storage | 200 MB free | 500 MB free |
| Host | VST2, VST3, or AAX64 compatible DAW | 64-bit DAW with VST3 support |
​
## Recipes

### Recipe 1: Collapse the mix bus bass to mono

Center all sub content on the full mix before mastering.

1. Insert Monofilter on the master bus after the mix compression stage.
2. Set the crossover frequency to 120 Hz as a starting point.
3. Pull the stereo width control down until the low band reads fully mono.
4. A/B the mix against your reference at moderate level and adjust crossover if the low end feels thin.

**Gotcha:** A crossover set too high can mono out bass guitars and low toms, which thins rock and live drum material.

### Recipe 2: Keep a stereo synth pad while monoing the sub

Retain width on mid bass layers without losing a solid low end.

1. Solo the bass layers and identify where the sub content sits in the spectrum.
2. Set the crossover just above the lowest synth fundamental, around 100 to 140 Hz.
3. Apply mono collapse to the low band only and leave the upper band untouched.
4. Unsolo and check the pad width by ear in stereo.

**Gotcha:** Overlapping pads with fundamentals below the crossover will partially fold, so layer a dedicated sub oscillator instead.

### Recipe 3: Prepare a club master for a vinyl cut
​
Avoid out of phase low frequencies that cause cutting problems.

1. Insert Monofilter as the last processor in the mastering chain.
2. Sweep the crossover down to 90 to 100 Hz to protect the kick and bass weight.
3. Confirm the low band is fully mono and watch the correlation meter on a goniometer.
4. Export the master at the session sample rate required by the cutting engineer.

**Gotcha:** A mono low end does not fix phase cancellation above the crossover, so check the full spectrum separately.

### Recipe 4: Check translation on a phone speaker

Make sure the bass does not vanish on small playback devices.

1. Bypass and engage Monofilter repeatedly while listening on a single small speaker.
2. Raise the crossover to around 150 Hz and compare perceived low end against the bypass.
3. Adjust the width amount in small increments until the bass holds on the small speaker.
4. Note the setting that preserved the most low end and keep it for the session.

**Gotcha:** Excessive mono collapse can make some sub layers disappear on phone speakers that roll off below 300 Hz.

### Recipe 5: Save and recall a preset for a project template

Reuse your preferred bass settings across sessions.

1. Dial in your crossover and width values on the master bus.
2. Open the plugin preset menu and choose Save As.
3. Name the preset after the project type, for example Club Master 100Hz.
4. Save your DAW session as a template so the plugin loads with the preset applied.

**Gotcha:** Presets store crossover and width but not host automation, so re-arm any automation lanes after loading a fresh session.

### Recipe 6: Automate the crossover across song sections

Widen or tighten bass treatment between the verse and the drop.

1. Enable the crossover parameter for host automation in your DAW.
2. Draw a higher crossover value over the intro and a lower one under the drop.
3. Automate the width parameter to open slightly through the breakdown.
4. Play the full arrangement and smooth any abrupt parameter jumps with curve editing.

**Gotcha:** Very fast automation moves on the crossover can cause audible low end pumping, so keep the ramps gentle.

## FAQ

### Does Monofilter work as a VST3 in current Windows DAWs?

Yes, it ships as VST2, VST3, and AAX64 builds, and VST3 is the recommended format for recent 64-bit Windows hosts.

### Can I use Monofilter on individual tracks instead of the master?

Yes, it can sit on any insert, which is useful for mono summing a bass bus or a parallel low end layer before the master.

### Does the plugin affect frequencies above the crossover?

No, the mono collapse is limited to the low band you set with the crossover control, so the rest of the spectrum keeps its stereo image.

### What sample rates does Monofilter support in a Windows session?

It runs at standard host sample rates up to 192 kHz, so it works in both 44.1 kHz mix sessions and higher rate mastering projects.

## Notes

Nugen Audio and Monofilter are trademarks of Nugen Audio. This page is an independent guide and is not affiliated with or endorsed by the vendor. Plugin formats, presets, and host behavior depend on your DAW version and installation.

<!-- m:7b4aa07fe8 -->

