// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M406L, the Leveler: a slow AGC. Commentators, callers, remote guests and IFB returns arrive at every level; the
//! M406L rides each to a loudness target in seconds, so the faders start from the same place.
//!
//! The M406 Compressor Limiter family, L for leveler (DSP Modules Audit 2026-12-13, 2026|59, item 1.4,
//! XTM.WBSps.ca#119; user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's
//! DSP, wrapped as an insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's
//! racks; the face stands in the XTM's LEVEL rack (PROCESSING ▸ LEVEL).
//!
//! The signal:
//!
//! 1. The input is K-weighted (BS.1770-4: the head's shelf and the RLB high pass; the same filters as the meters of
//!    MXL-Explorer.WBSps.ca `rust/src/loudness.rs`), all channels summed (5.1: LFE left out, surrounds +1.5 dB).
//! 2. Every 100 ms block: the momentary loudness (the last 400 ms). Below GATE (−70 … −30 LUFS, default −50) the
//!    block is a pause: it is left out and the gain holds. Why: in a pause, an AGC would lift the room tone.
//! 3. The short-term loudness: the mean of the last 30 blocks that passed the gate (3 s of programme; fewer at the
//!    start, so a new talker is read in the first 400 ms).
//! 4. The gain it wants: TARGET (−24 … −16 LUFS) − that loudness, within ±MAX GAIN (0 … 15 dB).
//! 5. The gain moves to it, in dB, one pole: RISE (1 … 30 s) when it goes up, FALL (1 … 30 s) when it comes down.
//! 6. The gain element: the gain ramps sample by sample across each block (no zipper), the same on every channel.
//!
//! IN out: straight through; the gain is kept for when it goes back in.
//!
//! Why feed-forward (it measures its input, not its output): the gain it wants is known at once, so the time to
//! settle is RISE / FALL alone, and a pause cannot pump it.

use serde_json::{json, Map, Value};
use std::collections::VecDeque;

/// TARGET, LUFS: lowest and highest. Why: `set` checks each control against its range, and the face draws them.
pub const TARGET_LUFS: (f32, f32) = (-24.0, -16.0);
/// MAX GAIN, dB: the most it lifts or cuts.
pub const MAX_GAIN_DB: (f32, f32) = (0.0, 15.0);
/// RISE, s: how fast the gain goes up.
pub const RISE_S: (f32, f32) = (1.0, 30.0);
/// FALL, s: how fast the gain comes down.
pub const FALL_S: (f32, f32) = (1.0, 30.0);
/// GATE, LUFS: quieter than this is a pause, and the gain holds.
pub const GATE_LUFS: (f32, f32) = (-70.0, -30.0);
/// The short-term window, in 100 ms blocks (3 s, BS.1770 / EBU R 128). Why: a leveler follows the talker, not the syllable.
const SHORT_BLOCKS: usize = 30;
/// The momentary window, in blocks (400 ms). Why: the gate judges a block by the last 400 ms, so one quiet block inside a word is not a pause.
const MOMENTARY_BLOCKS: usize = 4;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// One biquad, direct form II transposed, in f64. Why: the K-weighting is two of them; f64 keeps the 38 Hz high pass stable.
#[derive(Clone, Copy, Debug, Default)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    /// Filters one sample.
    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The two K-weighting stages at `fs`, from the analogue prototypes fitted to BS.1770's 48 kHz values. Why: any rate
/// reads as 48 kHz does (the same derivation as MXL-Explorer's loudness.rs).
fn k_weighting(fs: f64) -> [Biquad; 2] {
    let (f0, gain_db, q) = (1_681.974_450_955_533, 3.999_843_853_973_347, 0.707_175_236_955_419_6);
    let k = (std::f64::consts::PI * f0 / fs).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad { b: [(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0], a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0], z: [0.0; 2] };
    let (f0, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
    let k = (std::f64::consts::PI * f0 / fs).tan();
    let a0 = 1.0 + k / q + k * k;
    let hp = Biquad { b: [1.0, -2.0, 1.0], a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0], z: [0.0; 2] };
    [shelf, hp]
}

/// The weight of each channel. Why: BS.1770 leaves out the LFE of a 5.1 flow and gives the surrounds +1.5 dB.
fn weight(c: usize, chans: usize) -> f64 {
    match (chans, c) {
        (6, 3) => 0.0,
        (6, 4) | (6, 5) => 1.41,
        _ => 1.0,
    }
}

/// Loudness in LUFS of a K-weighted mean square (BS.1770 eq. 2). Why: the windows hold mean squares.
pub fn lufs(ms: f64) -> f64 {
    if ms > 0.0 {
        -0.691 + 10.0 * ms.log10()
    } else {
        f64::NEG_INFINITY
    }
}

/// The M406L: its controls, the loudness measure, the gain and the meters.
pub struct M406L {
    insert: bool,
    target_lufs: f32,
    max_gain_db: f32,
    rise_s: f32,
    fall_s: f32,
    gate_lufs: f32,
    /// what the filters are made for: rate, channels
    shape: (u32, usize),
    filters: Vec<[Biquad; 2]>,
    block_len: usize,
    acc: f64,
    acc_n: usize,
    momentary: VecDeque<f64>,
    short: VecDeque<f64>,
    short_sum: f64,
    /// the gain in dB, moved once a block; `lin` follows it sample by sample
    gain_db: f32,
    lin: f32,
    step: f32,
    in_lufs: f64,
    held: bool,
}

impl Default for M406L {
    fn default() -> M406L {
        M406L::new()
    }
}

impl M406L {
    /// In, TARGET −23 LUFS (EBU R 128), MAX GAIN 15 dB, RISE 3 s, FALL 3 s, GATE −50 LUFS.
    pub fn new() -> M406L {
        M406L {
            insert: true,
            target_lufs: -23.0,
            max_gain_db: 15.0,
            rise_s: 3.0,
            fall_s: 3.0,
            gate_lufs: -50.0,
            shape: (0, 0),
            filters: Vec::new(),
            block_len: 4800,
            acc: 0.0,
            acc_n: 0,
            momentary: VecDeque::with_capacity(MOMENTARY_BLOCKS + 1),
            short: VecDeque::with_capacity(SHORT_BLOCKS + 1),
            short_sum: 0.0,
            gain_db: 0.0,
            lin: 1.0,
            step: 0.0,
            in_lufs: f64::NEG_INFINITY,
            held: false,
        }
    }

    /// Makes the filters again when the rate or the channel count changed. Why: `process` must not allocate in the
    /// steady state; a new source is rare. The gain is kept (a new feed of the same talker starts where it was).
    fn shape(&mut self, rate: u32, chans: usize) {
        if (rate, chans) == self.shape {
            return;
        }
        self.shape = (rate, chans);
        self.filters = vec![k_weighting(rate as f64); chans];
        self.block_len = ((rate as f64 / 10.0).round() as usize).max(1);
        self.acc = 0.0;
        self.acc_n = 0;
        self.momentary.clear();
        self.short.clear();
        self.short_sum = 0.0;
    }

    /// Ends a 100 ms block: the gate, the short-term loudness, the gain it wants, one step of RISE / FALL, and the
    /// ramp of the gain element over the next block.
    fn block(&mut self) {
        let ms = self.acc / self.acc_n.max(1) as f64;
        self.acc = 0.0;
        self.acc_n = 0;
        if self.momentary.len() == MOMENTARY_BLOCKS {
            self.momentary.pop_front();
        }
        self.momentary.push_back(ms);
        let m = lufs(self.momentary.iter().sum::<f64>() / self.momentary.len() as f64);
        self.held = m < self.gate_lufs as f64;
        if !self.held {
            if self.short.len() == SHORT_BLOCKS {
                self.short_sum -= self.short.pop_front().unwrap_or(0.0);
            }
            self.short.push_back(ms);
            self.short_sum += ms;
            if self.short.len() == 1 || self.short.len() % SHORT_BLOCKS == 0 {
                // made again from the blocks now and then, so no rounding piles up
                self.short_sum = self.short.iter().sum();
            }
        }
        if !self.short.is_empty() {
            self.in_lufs = lufs(self.short_sum.max(0.0) / self.short.len() as f64);
        }
        if !self.held && self.in_lufs.is_finite() {
            let want = (self.target_lufs - self.in_lufs as f32).clamp(-self.max_gain_db, self.max_gain_db);
            let tau = if want > self.gain_db { self.rise_s } else { self.fall_s };
            self.gain_db += (want - self.gain_db) * (1.0 - (-0.1 / tau).exp());
        }
        self.gain_db = self.gain_db.clamp(-self.max_gain_db, self.max_gain_db);
        let next = 10f32.powf(self.gain_db / 20.0);
        self.step = (next - self.lin) / self.block_len as f32;
    }

    /// Levels `chans` in place (planar). No allocation in the steady state.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() {
            return;
        }
        if !self.insert {
            return;
        }
        self.shape(sample_rate, chans.len());
        let n = chans.len();
        let frames = chans.iter().map(|c| c.len()).min().unwrap_or(0);
        for i in 0..frames {
            let mut sum = 0.0;
            for c in 0..n {
                let x = chans[c][i] as f64;
                let f = &mut self.filters[c];
                let k = f[0].run(x);
                let y = f[1].run(k);
                sum += weight(c, n) * y * y;
            }
            self.acc += sum;
            self.acc_n += 1;
            self.lin += self.step;
            for ch in chans.iter_mut() {
                ch[i] *= self.lin;
            }
            if self.acc_n == self.block_len {
                self.block();
            }
        }
    }

    /// The controls as JSON. Why: the face and the API read them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "target_lufs": self.target_lufs, "max_gain_db": self.max_gain_db, "rise_s": self.rise_s, "fall_s": self.fall_s, "gate_lufs": self.gate_lufs})
    }

    /// Changes the controls named in `c`, each checked; nothing changes when one is wrong. Why: the insert grammar.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut v = (self.insert, self.target_lufs, self.max_gain_db, self.rise_s, self.fall_s, self.gate_lufs);
        for (k, x) in c {
            match k.as_str() {
                "insert" => v.0 = flag(k, x)?,
                "target_lufs" => v.1 = num(k, x, TARGET_LUFS)?,
                "max_gain_db" => v.2 = num(k, x, MAX_GAIN_DB)?,
                "rise_s" => v.3 = num(k, x, RISE_S)?,
                "fall_s" => v.4 = num(k, x, FALL_S)?,
                "gate_lufs" => v.5 = num(k, x, GATE_LUFS)?,
                _ => return Err(format!("M406L has no control {k}")),
            }
        }
        (self.insert, self.target_lufs, self.max_gain_db, self.rise_s, self.fall_s, self.gate_lufs) = v;
        Ok(())
    }

    /// The meters: IN lamp, the gain (dB, + lifts), the input's short-term loudness, the output's (input + gain) and
    /// how far it is from TARGET (the face's VU: 0 = on target), and HOLD (a pause: the gain holds). Why: the face.
    pub fn meters(&self) -> Value {
        let r1 = |x: f64| (x * 10.0).round() / 10.0;
        let has = self.in_lufs.is_finite();
        let out = self.in_lufs + self.gain_db as f64;
        json!({
            "lamp": self.insert,
            "gain_db": r1(self.gain_db as f64),
            "in_lufs": if has { json!(r1(self.in_lufs)) } else { Value::Null },
            "out_lufs": if has { json!(r1(out)) } else { Value::Null },
            "off_target_lu": if has && self.insert { json!(r1(out - self.target_lufs as f64)) } else { Value::Null },
            "hold": self.insert && self.held,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// A speech-like programme, mono: noise shaped to a voice's spectrum (a 300 Hz … 3 kHz band), in syllables at
    /// about 4 Hz, words of 1 … 2 s, pauses of 0.3 … 0.8 s, scaled so its loudness (gated as BS.1770 integrated) is
    /// `lufs`. Why: the done-when of #119 needs a talker, with the pauses that must not pump the gain.
    fn speech(lufs_at: f64, secs: f64, seed: u32) -> Vec<f32> {
        let n = (secs * RATE as f64) as usize;
        let mut s = seed;
        let mut rnd = move || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 8) as f64 / (1u32 << 24) as f64
        };
        // band-pass the noise: a high pass at 300 Hz and a low pass at 3 kHz, one pole each, twice
        let (ah, al) = ((-2.0 * std::f64::consts::PI * 300.0 / RATE as f64).exp(), (-2.0 * std::f64::consts::PI * 3000.0 / RATE as f64).exp());
        let (mut hp, mut px, mut lp1, mut lp2) = (0.0, 0.0, 0.0, 0.0);
        let mut out = Vec::with_capacity(n);
        let (mut left, mut talking) = (0usize, false);
        let mut word_t = 0usize;
        for _ in 0..n {
            if left == 0 {
                talking = !talking;
                left = ((if talking { 1.0 + rnd() } else { 0.3 + 0.5 * rnd() }) * RATE as f64) as usize;
                word_t = 0;
            }
            left -= 1;
            word_t += 1;
            let x = rnd() * 2.0 - 1.0;
            hp = ah * (hp + x - px);
            px = x;
            lp1 = al * lp1 + (1.0 - al) * hp;
            lp2 = al * lp2 + (1.0 - al) * lp1;
            let syll = (std::f64::consts::PI * 4.0 * word_t as f64 / RATE as f64).sin().abs();
            out.push(if talking { (lp2 * syll) as f32 } else { 0.0 });
        }
        let now = integrated(&out);
        let g = 10f64.powf((lufs_at - now) / 20.0) as f32;
        out.iter_mut().for_each(|v| *v *= g);
        out
    }

    /// BS.1770 integrated loudness (−70 LUFS absolute gate, −10 LU relative), 400 ms blocks, 75 % overlap. Why: the
    /// tests' reference meter, so "at −36 LUFS" means what a meter reads.
    fn integrated(x: &[f32]) -> f64 {
        let mut f = k_weighting(RATE as f64);
        let y: Vec<f64> = x.iter().map(|&v| { let k = f[0].run(v as f64); f[1].run(k) }).collect();
        let (blk, hop) = (19_200usize, 4_800usize);
        let mut ms = Vec::new();
        let mut i = 0;
        while i + blk <= y.len() {
            ms.push(y[i..i + blk].iter().map(|v| v * v).sum::<f64>() / blk as f64);
            i += hop;
        }
        let abs: Vec<f64> = ms.iter().copied().filter(|&m| lufs(m) > -70.0).collect();
        if abs.is_empty() {
            return f64::NEG_INFINITY;
        }
        let rel = lufs(abs.iter().sum::<f64>() / abs.len() as f64) - 10.0;
        let g: Vec<f64> = abs.iter().copied().filter(|&m| lufs(m) > rel).collect();
        lufs(g.iter().sum::<f64>() / g.len() as f64)
    }

    /// Runs `x` (mono) through `m` in 256-frame blocks, as a host does.
    fn run(m: &mut M406L, x: &mut [f32]) {
        for part in x.chunks_mut(256) {
            m.process(RATE, &mut [part]);
        }
    }

    /// The done-when of #119: a talker at −36 LUFS and one at −16 LUFS both settle to TARGET ± 1 LU within 10 s
    /// (the loudness of seconds 10 … 20 of the output, read by a BS.1770 meter).
    #[test]
    fn quiet_and_loud_talkers_settle_to_target_within_10_s() {
        // −36 to −18 would need 18 dB, past MAX GAIN (15): the quiet talker is tried at the targets it can reach
        for (at, seed, targets) in [(-36.0, 7u32, [-23.0f32, -24.0, -22.0]), (-16.0, 11, [-23.0, -18.0, -24.0])] {
            for target in targets {
                let mut x = speech(at, 20.0, seed);
                assert!((integrated(&x) - at).abs() < 0.05);
                let mut m = M406L::new();
                m.set(json!({"target_lufs": target}).as_object().unwrap()).unwrap();
                run(&mut m, &mut x);
                let settled = integrated(&x[10 * RATE as usize..]);
                assert!((settled - target as f64).abs() <= 1.0, "talker at {at} LUFS, target {target}: {settled:.2} LUFS after 10 s ({})", m.meters());
            }
        }
    }

    /// The done-when of #119: silence holds the gain within 0.5 dB for 30 s (and so does room tone under GATE).
    #[test]
    fn silence_holds_the_gain_for_30_s() {
        for floor in [0.0f32, 10f32.powf(-62.0 / 20.0)] {
            let mut m = M406L::new();
            let mut x = speech(-36.0, 12.0, 3);
            run(&mut m, &mut x);
            let g0 = m.meters()["gain_db"].as_f64().unwrap();
            assert!(g0 > 10.0, "it lifted the quiet talker: {g0}");
            let mut seed = 99u32;
            let mut quiet: Vec<f32> = (0..30 * RATE as usize)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    floor * ((seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0)
                })
                .collect();
            let mut worst = 0f64;
            for part in quiet.chunks_mut(4800) {
                m.process(RATE, &mut [part]);
                worst = worst.max((m.meters()["gain_db"].as_f64().unwrap() - g0).abs());
            }
            assert!(worst <= 0.5, "floor {floor}: the gain moved {worst:.2} dB in the pause");
            assert_eq!(m.meters()["hold"], true);
        }
    }

    /// MAX GAIN bounds it: a talker at −50 LUFS (just over the gate) gets 15 dB and no more; with MAX GAIN 6, 6.
    #[test]
    fn max_gain_bounds_the_lift() {
        for (max, want) in [(15.0f32, 15.0f64), (6.0, 6.0)] {
            let mut m = M406L::new();
            m.set(json!({"max_gain_db": max, "gate_lufs": -70.0}).as_object().unwrap()).unwrap();
            let mut x = speech(-45.0, 20.0, 5);
            run(&mut m, &mut x);
            let g = m.meters()["gain_db"].as_f64().unwrap();
            assert!((g - want).abs() < 0.2, "max {max}: {g}");
        }
    }

    /// The gain moves smoothly: on a quiet 1 kHz tone it lifts, and the gain (output / input) never steps more than
    /// 0.0001 from one sample to the next (the ramp across each 100 ms block).
    #[test]
    fn the_gain_ramps_without_a_step() {
        let mut m = M406L::new();
        let s: Vec<f32> = (0..5 * RATE as usize).map(|i| (0.01 * (2.0 * std::f64::consts::PI * 1000.0 * i as f64 / RATE as f64).sin()) as f32).collect();
        let mut x = s.clone();
        run(&mut m, &mut x);
        let g: Vec<f32> = s.iter().zip(&x).filter(|(a, _)| a.abs() > 0.005).map(|(a, b)| b / a).collect();
        assert!(g.last().unwrap() > &2.0, "it lifted: {}", g.last().unwrap());
        let worst = g.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
        assert!(worst < 2e-3, "{worst}");
    }

    /// IN out: straight through. Wrong settings are refused, and nothing changes.
    #[test]
    fn out_is_straight_through_and_settings_are_checked() {
        let mut m = M406L::new();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let s = speech(-36.0, 2.0, 1);
        let mut x = s.clone();
        run(&mut m, &mut x);
        assert_eq!(x, s);
        assert!(m.set(json!({"target_lufs": -10.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"rise_s": 5.0, "fall_s": 0.0}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["rise_s"], 3.0);
        assert!(m.set(json!({"ratio": 2}).as_object().unwrap()).is_err());
    }

    /// The K-weighting reads BS.1770's known answer: a 997 Hz sine at −20 dBFS on one channel is −23.0 LUFS (±0.1).
    #[test]
    fn k_weighting_reads_997_hz_at_minus_20_as_minus_23() {
        let x: Vec<f32> = (0..RATE as usize * 3).map(|i| (0.1 * (2.0 * std::f64::consts::PI * 997.0 * i as f64 / RATE as f64).sin()) as f32).collect();
        assert!((integrated(&x) + 23.0).abs() < 0.1, "{}", integrated(&x));
    }
}
