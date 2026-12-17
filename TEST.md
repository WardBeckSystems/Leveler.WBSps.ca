# Test: M406L Leveler

## Automated

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Leveler.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-leveler` from a workspace that patches it in. Known answers:

- **quiet_and_loud_talkers_settle_to_target_within_10_s** (the done-when of XTM.WBSps.ca#119): a talker (band-limited
  noise in syllables, words and pauses) at −36 LUFS and one at −16 LUFS, 20 s each, mono, in 256-frame blocks. Seconds
  10 … 20 of the output, read by a BS.1770 integrated meter, are within ±1 LU of TARGET: at −23, −24 and −22 LUFS for
  the quiet talker (−18 would need more than MAX GAIN), at −23, −18 and −24 LUFS for the loud one. They read within
  0.5 LU.
- **silence_holds_the_gain_for_30_s** (the done-when): after 12 s of the quiet talker (gain over +10 dB), 30 s of
  digital silence, then 30 s of room tone at −62 dBFS: the gain moves less than 0.5 dB (it does not move at all), HOLD lit.
- **max_gain_bounds_the_lift**: a talker at −45 LUFS gets +15 dB, or +6 with MAX GAIN 6, and no more.
- **the_gain_ramps_without_a_step**: on a quiet 1 kHz tone, the gain lifts and never steps more than 0.002 from one
  sample to the next.
- **k_weighting_reads_997_hz_at_minus_20_as_minus_23**: the BS.1770 known answer, ±0.1 LU.
- **out_is_straight_through_and_settings_are_checked**.

The insert wrapper and its golden file (`tests/golden/M406L.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Leveler.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on PROCESSING ▸
LEVEL (the M406Ls in bucket 2, nothing spilling out of a module), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM, PROCESSING ▸ LEVEL, bucket 2.

1. On an M406L pick a flow on the RECEIVER: a commentator, a caller. Its output is `<source>.Leveled`.
2. Talk quietly, then loudly: the gain screen rides (+ lifts, − cuts); the VU settles at 0 (on TARGET) in seconds.
3. Stop talking: HOLD lights, the gain screen shows HLD and stays where it was.
4. TARGET: the red screen follows to 0.5 LU; a loudness meter on the output follows.
5. IN off: straight through.
6. Click the yellow label: write a name, 8 letters.
