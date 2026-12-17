# M406L Leveler

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M406L Leveler** | RIDES SPEECH TO ONE LOUDNESS | [#level-2](https://xtm.wbsps.ca/#level-2) | new; from [M406](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M406-Compressor-Limiter) | [wbs-leveler](https://github.com/WardBeckSystems/M406L-Leveler.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A slow AGC for the Ward-Beck XTM and the Ward-Beck Audio Tap. Commentators, callers, remote guests and IFB returns
arrive at every level; the M406L rides each to a **loudness target** (BS.1770 short-term, K-weighted) in seconds, so
the faders start from the same place. In a pause it holds its gain, so it never lifts the room.

The M406 Compressor Limiter family, L for leveler. From the DSP Modules Audit of 2026-12-13 (2026|59), item 1.4
([XTM.WBSps.ca#119](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/119)); it stands in the XTM's LEVEL bucket
(PROCESSING ▸ LEVEL, bucket 2).

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M406L Leveler" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LEVEL in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M406L for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#level-2](https://xtm.wbsps.ca/#level-2). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH LEV until its lamp lights.
5. TURN TARGET to the loudness you want.
6. TURN MAX for the most gain change.
7. WATCH the needle settle at 0 VU.
<!-- /made:use -->

## Controls

| Control  | Range            | What it does |
|----------|------------------|--------------|
| IN       | in / out         | out: straight through (the gain is kept for when it goes back in) |
| TARGET   | −24 … −16 LUFS   | where it rides the programme to (default −23) |
| MAX GAIN | 0 … 15 dB        | the most it lifts or cuts (default 15) |
| RISE     | 1 … 30 s         | how fast the gain goes up (default 3) |
| FALL     | 1 … 30 s         | how fast the gain comes down (default 3) |
| GATE     | −70 … −30 LUFS   | quieter than this (momentary) is a pause: the gain holds (default −50) |

Meters: `gain_db`, `in_lufs`, `out_lufs`, `off_target_lu` (the VU: 0 = on target), `hold`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M406L | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M406L | out | `wbs-rack-m406l`, named `<source>.Leveled` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m406l/target_lufs` is `GetRacksM406lTargetLufs` and `SetRacksM406lTargetLufs`; by OSC, the address `/racks/m406l/target_lufs`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M406L.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M406L",
  "module": "M406L",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "target_lufs": -23,
    "max_gain_db": 15,
    "rise_s": 3,
    "fall_s": 3,
    "gate_lufs": -50,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "…": "2 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M406L","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M406L","settings":{"target_lufs":-23}}'
curl -s localhost:8467/api/racks -d '{"id":"M406L","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m406l/on` | M406L · IN | bool | true, false | – | – | get, set |
| `racks/m406l/insert` | M406L · INSERT | bool | true, false | – | – | get, set |
| `racks/m406l/target_lufs` | M406L · TARGET | number | −24 … −16 | LUFS | 0.5 | get, set |
| `racks/m406l/max_gain_db` | M406L · MAX GAIN | number | 0 … 15 | dB | 0.5 | get, set |
| `racks/m406l/rise_s` | M406L · RISE | number | 1 … 30 | s | 0.5 | get, set |
| `racks/m406l/fall_s` | M406L · FALL | number | 1 … 30 | s | 0.5 | get, set |
| `racks/m406l/gate_lufs` | M406L · GATE | number | −70 … −30 | LUFS | 1 | get, set |
| `racks/m406l/pre_gain_db` | M406L · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m406l/pre_drive` | M406L · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m406l/out_drive` | M406L · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m406l/out_db` | M406L · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-leveler`](https://github.com/WardBeckSystems/M406L-Leveler.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const TARGET_LUFS: (f32, f32) = (-24.0, -16.0)` | TARGET, LUFS: lowest and highest. |
| `const MAX_GAIN_DB: (f32, f32) = (0.0, 15.0)` | MAX GAIN, dB: the most it lifts or cuts. |
| `const RISE_S: (f32, f32) = (1.0, 30.0)` | RISE, s: how fast the gain goes up. |
| `const FALL_S: (f32, f32) = (1.0, 30.0)` | FALL, s: how fast the gain comes down. |
| `const GATE_LUFS: (f32, f32) = (-70.0, -30.0)` | GATE, LUFS: quieter than this is a pause, and the gain holds. |
| `fn lufs(ms: f64) -> f64` | Loudness in LUFS of a K-weighted mean square (BS.1770 eq. |
| `struct M406L` | The M406L: its controls, the loudness measure, the gain and the meters. |
| `fn new() -> M406L` (`M406L`) | In, TARGET −23 LUFS (EBU R 128), MAX GAIN 15 dB, RISE 3 s, FALL 3 s, GATE −50 LUFS. |
| `fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]])` (`M406L`) | Levels `chans` in place (planar). |
| `fn settings(&self) -> Value` (`M406L`) | The controls as JSON. |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M406L`) | Changes the controls named in `c`, each checked; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`M406L`) | The meters: IN lamp, the gain (dB, + lifts), the input's short-term loudness, the output's (input + gain) and how far it is from TARGET (the face's VU: 0 = on … |

Insert id: `M406L`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `gain_db`, `in_lufs`, `out_lufs`, `off_target_lu`, `hold`.

### Face

| Export | File | What it is |
|---|---|---|
| `m406l(id, labels, rackBreak)` | [web/M406L.ts](web/M406L.ts) | Makes an M406L face with id `id`; `labels` keeps the yellow labels (the bucket's store, kept in the statebase). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `target_lufs`, `max_gain_db`, `gate_lufs`, `rise_s`, `fall_s`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-screen`, `data-level-label`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-leveler = { git = "https://github.com/WardBeckSystems/M406L-Leveler.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
// Twenty seconds of a quiet tone: the gain lifts it to TARGET.
use wbs_leveler::M406L;
use serde_json::json;

fn main() {
    let mut m = M406L::new();
    m.set(json!({"target_lufs": -23.0, "rise_s": 3.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..960000).map(|i| 0.02 * (i as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        m.process(48000, &mut [l, r]); // planar blocks, changed in place
    }
    println!("{}", m.meters());
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-leveler` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M406L` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M406L` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Leveler.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/level-view.ts`):

  ```ts
  import { m406l } from '../../Leveler.WBSps.ca/web/M406L';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Leveler.WBSps.ca
```
<!-- /made:test -->

## On a job

Put one on each voice before its fader. The voices then come to the faders at the same loudness. The change is slow, so
put a compressor or a limiter after it for fast peaks. Set GATE just above the room noise.

## How it works

1. The input is K-weighted (the BS.1770 shelf and high pass), the channels summed with the BS.1770 weights.
2. Every 100 ms the momentary loudness (400 ms) is checked against GATE: a pause is left out and the gain holds.
3. The short-term loudness: the last 3 s of programme that passed the gate.
4. The gain wanted is TARGET minus that, within ±MAX GAIN; the gain moves to it with RISE or FALL.
5. The gain ramps sample by sample across each block, the same on every channel.

## Layout

- `rust/`: the DSP, crate `wbs-leveler` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M406L`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M406L` … `M406L.10`, output
  `<source>.Leveled`).
- `web/M406L.ts`: the face, for the XTM's LEVEL bucket (`src/views/level-view.ts` in the XTM).
- [rust/examples/use_it.rs](rust/examples/use_it.rs): the module in your own Rust program.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
