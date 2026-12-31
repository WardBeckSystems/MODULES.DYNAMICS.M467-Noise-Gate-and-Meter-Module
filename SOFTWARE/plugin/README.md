# M467 Noise Gate: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

The Ward-Beck M467 Noise Gate (1976) as a **VST3 / CLAP plugin** with its front panel and edgewise VU,
and as the DSP the **Ward-Beck Audio Tap** runs as an insert.

**Download** the VST3 / CLAP for Windows, macOS and Linux from this repo's [releases](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M467-Noise-Gate-and-Meter-Module/releases/latest). All Ward-Beck plugins: [Ward-Beck Plugin Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core#plugins).

| Control | Range | What it does |
|---|---|---|
| NG | in / out | gate in; the red lamp is lit while the gate is holding the signal down |
| THLD | −50 … 0 dB | where the gate opens (panel dB: 0 = −20 dBFS) |
| ATTEN | 0 … 50 dB | how far the closed gate turns the signal down |
| RLS | 0.1 … 5 s | release |
| FAST (lever) | off / on | 0.2 ms attack instead of 1 ms |
| GATE | lamp | green while the gate is open |
| COMP TIE OUT / 1 / 2 | interlocked | ties the gate to a compressor link bus on the console; kept as set (no link here) |
| VU | −20 … +3 | the output, 300 ms, 0 VU = −20 dBFS RMS |

The key is high-passed at 80 Hz (18 dB/octave) so rumble doesn't hold the gate open; the gain moves on a
soft curve and is slewed over 1 ms so it never clicks.

## Build

```bash
cargo xtask bundle wbs-m467 --release        # target/bundled/wbs-m467.vst3 and wbs-m467.clap
cargo run --release --features standalone --bin wbs-m467-standalone   # the panel in a window
cargo test --locked --no-default-features    # the DSP's tests, as the release runs them (all tests: TEST.md)
```

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

**Sources.** The signal path is ported from the WBS VST suite (`M467_Noise_Gate`). The panel layout follows
a concept rendering (`Ward-Beck-Plugin-Core/art/concept-rack-gemini.svg`, drawn there as "M407"); the
FAST lever and COMP TIE are *inferred* from that rendering, not a factory drawing.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
