# M467 Noise Gate — plugin manual

The Ward-Beck M467 (1976|9) is the console's Noise Gate and Meter Module: a noise gate with a green GATE lamp that is
on while the gate passes signal and off while it holds the signal down, and a meter, with COMP TIE keys for the
console's compressor link. This plugin is that module as a VST3 / CLAP plugin and a standalone program, drawn as its
front panel with the edgewise VU. The same DSP runs as an insert in the Ward-Beck Audio Tap and the XTM.

## Install

Free. No key, no activation.

| OS | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3` | `~/.clap` |
| Windows | `C:\Program Files\Common Files\VST3` | `C:\Program Files\Common Files\CLAP` |
| macOS | `/Library/Audio/Plug-Ins/VST3` or `~/Library/Audio/Plug-Ins/VST3` | `/Library/Audio/Plug-Ins/CLAP` or `~/Library/Audio/Plug-Ins/CLAP` |

Copy `wbs-m467.vst3` and `wbs-m467.clap` there and rescan in the host. Release builds are on the
[releases page](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M467-Noise-Gate-and-Meter-Module/releases/latest).

Standalone: `wbs-m467-standalone` opens the panel in a window without a DAW. It uses JACK when JACK is running and
falls back to no audio otherwise. Useful flags (`--help` lists all):

- `--backend dummy` runs the panel with no audio device; `--backend alsa` (Linux), `coreaudio` (macOS), `wasapi` (Windows)
- `--input-device` / `--output-device` pick the devices for ALSA, CoreAudio and WASAPI (no input is connected unless one is named)
- `--connect-jack-inputs system:capture_1,system:capture_2` wires the JACK inputs
- `--sample-rate` (default 48000) and `--period-size` (default 512); JACK sets its own

Build from this folder:

```bash
cargo xtask bundle wbs-m467 --release                                   # target/bundled/wbs-m467.vst3 and .clap
cargo run --release --features standalone --bin wbs-m467-standalone      # the standalone
```

## The panel

![The M467 panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: the WBS badge and model number at the top, the WBS logo at the bottom
right (a click opens ward-beck.ca).

## Controls

Panel dB are dBFS + 20: 0 on the panel is −20 dBFS, the console's nominal level.

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | COMP TIE 2 | in / out | out | Ties the module to the console's compressor link 2. Stored with the session; no effect on the audio in the plugin. |
| 2 | VU (edgewise) | −20 … +3 VU | needle at rest | The output: RMS over 300 ms, the channels averaged, 0 VU = −20 dBFS. |
| 3 | COMP TIE 1 | in / out | out | Compressor link 1, as 2. |
| 4 | COMP TIE OUT | in / out | in | No link. OUT, 1 and 2 are interlocked: the one clicked stays in, the others come out. |
| 5 | FAST (lever) | off / on | off | Opening attack 0.2 ms instead of 1 ms. Use it on percussive sources so the first transient is not cut. |
| 6 | GATE lamp (green) | lamp | off | Lit while NG is in and the gate is open. |
| 7 | ATTEN | 0 … 50 dB | 40.0 dB | How far the closed gate turns the signal down. Less (10 … 20 dB) sounds more natural on spill; more for silence between notes. |
| 8 | THLD | −50 … 0 dB | −10.0 dB (−30 dBFS) | Where the gate opens. At THLD the gain is half-way; it moves on a soft curve either side. |
| 9 | RLS | 0.1 … 5 s | 0.50 s | Release: how fast the key's level falls away once the signal drops, and so how long the gate takes to close. |
| 10 | NG | in / out | in | Gate in. Out: the gain glides to unity over 1 ms and the lamps go dark. |
| 11 | NG lamp (red) | lamp | on with no audio | Lit while NG is in and the gate is holding the signal down. |

## Pressed in

![The M467 panel with FAST thrown and COMP TIE 2 in](manual/panel-pressed.png)

The FAST lever is thrown up (on), and COMP TIE 1 then 2 were clicked, so 2 stays in and OUT came out. NG was in already.

## Signal flow

Each channel is gated on its own key.

```mermaid
flowchart LR
  IN[channel in] --> HPF[key high-pass 80 Hz, 18 dB/octave]
  HPF --> ENV[envelope: attack 1 ms or 0.2 ms FAST, release RLS]
  ENV --> CURVE[soft curve round THLD, floor = -ATTEN]
  NG{NG} --> CURVE
  CURVE --> SLEW[gain slewed over 1 ms]
  IN --> VCA[gain]
  SLEW --> VCA
  VCA --> OUT[channel out]
  OUT --> VU[VU: RMS 300 ms]
```

## Operating tips

- Knobs: drag up / down; hold Shift for fine moves; scroll moves 1 % per notch; double-click returns the default. Hovering shows the name and value.
- Push-buttons latch: click to toggle. Pressed in is on; the cap sits lower and darker. COMP TIE is a radio group.
- The lever: click to throw it. Down-left is off, up-right is on.
- Set THLD while watching the lamps: green on the wanted signal, red in the gaps.
- The key ignores everything below 80 Hz, so rumble and hum do not hold the gate open.
- On a stereo pair each side opens on its own. To open both together, run it in the Tap with a mono KEY input.

## In the Ward-Beck Audio Tap

The Tap and the XTM's COMPRESSOR rack run this crate's DSP (`wbs-m467` built with `default-features = false`) through
Ward-Beck-Plugin-Core `inserts` as module `M467`; the XTM runs it as WebAssembly on a router input. There it also takes
a KEY input (channel n opens on key channel n; a mono key opens them all), and two deep settings not on the plugin
panel: the opening attack (0.05 … 50 ms, default 1 ms) and a HOLD (0 … 2000 ms, default 0). The plugin itself has no
side-chain input.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone |
| Channels | stereo in / out, or mono in / out |
| Sample rates | any the host runs (the key filter and time constants follow the rate) |
| Latency | 0 samples |
| Parameters | 8 |
| Automation | read once per audio block |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m467`; VST3 category Fx / Dynamics |

## Troubleshooting

- **No sound.** The gate is closed: the red lamp is lit. Lower THLD, or reduce ATTEN. 0 on the panel is −20 dBFS, so the default −10 opens at −30 dBFS.
- **The gate chatters on and off.** THLD sits on the signal's level. Move it, or lengthen RLS.
- **Low notes (bass, kick) do not open the gate.** The key is high-passed at 80 Hz. Lower THLD for them.
- **COMP TIE does nothing.** It is kept as set for the console; the plugin has no compressor link.
- **The host does not list the plugin.** Check the file is in the VST3 / CLAP folder above (the `.vst3` is a folder bundle; copy all of it) and rescan.
- **Standalone shows the panel but passes no audio (Linux).** JACK is not running, so it fell back to no audio. Start JACK, or run `--backend alsa --input-device <name> --output-device <name>`.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
