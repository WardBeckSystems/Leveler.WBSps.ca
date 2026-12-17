# M406L Leveler

A slow AGC for the Ward-Beck XTM and the Ward-Beck Audio Tap. Commentators, callers, remote guests and IFB returns
arrive at every level; the M406L rides each to a **loudness target** (BS.1770 short-term, K-weighted) in seconds, so
the faders start from the same place. In a pause it holds its gain, so it never lifts the room.

The M406 Compressor Limiter family, L for leveler. From the DSP Modules Audit of 2026-12-13 (2026|59), item 1.4
([XTM.WBSps.ca#119](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/119)); it stands in the XTM's LEVEL bucket
(PROCESSING ▸ LEVEL, bucket 2).

## On a job

Put one on each voice before its fader. The voices then come to the faders at the same loudness. The change is slow, so
put a compressor or a limiter after it for fast peaks. Set GATE just above the room noise.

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
