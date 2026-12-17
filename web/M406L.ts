/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M406L Leveler (DSP Modules Audit 2026-12-13, 2026|59, item 1.4; XTM.WBSps.ca#119; was LEV-1): a
 * slow AGC that rides commentators, callers, remote guests and IFB returns to a loudness target in seconds. The DSP
 * is this repo's rust/ (wbs-leveler), the insert "M406L" of Ward-Beck-Plugin-Core, run by the Audio Tap
 * (/api/racks); its output flow is `<source>.Leveled`.
 *
 *   the yellow label    8 letters the user writes (click: the dot keyboard)
 *   -23 LUFS            the red screen: TARGET, exact (the knob is coarse)
 *   +6.5 dB             the red screen: the gain it gives now (+ lifts, − cuts; HOLD in a pause)
 *   TARGET              −24 … −16 LUFS, the big knob
 *   MAX GAIN · GATE     0 … 15 dB either way · −70 … −30 LUFS (quieter is a pause: the gain holds)
 *   RISE · FALL         1 … 30 s: how fast the gain goes up · comes down
 *   the square VU       the output against TARGET: 0 VU = on target
 *   HOLD                the amber lamp: a pause, the gain holds
 *   IN                  the red key: in / out (out: straight through)
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/level-view.ts (the LEVEL rack).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import type { TapeStore } from '../../src/modules/masking-tape';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, mm; the left and right columns. Why: one module wide, as the M406B. */
const W = 55.49, C = W / 2, L = 15, R = 40.5;

/** The M406L panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'label', at: [C, 186], w: 52 },
    { kind: 'html', key: 'target', at: [C, 175], w: 52 },
    { kind: 'html', key: 'gain', at: [C, 165], w: 52 },
    { kind: 'knob', key: 'target_lufs', label: 'TARGET', at: [C, 143], d: 16, barrel: true, min: -24, max: -16, step: 0.5, unit: 'LUFS', ticks: 9, scale: [[-24, '-24'], [-22, '-22'], [-20, '-20'], [-18, '-18'], [-16, '-16']] },
    { kind: 'text', at: [C, 125], s: 'TARGET LUFS' },
    { kind: 'knob', key: 'max_gain_db', label: 'MAX GAIN', at: [L, 110], d: 12, min: 0, max: 15, step: 0.5, unit: 'dB', ticks: 4, scale: [[0, '0'], [6, '6'], [15, '15']] },
    { kind: 'text', at: [L, 96], s: 'MAX ±dB', size: 2 },
    { kind: 'knob', key: 'gate_lufs', label: 'GATE', at: [R, 110], d: 12, min: -70, max: -30, step: 1, unit: 'LUFS', ticks: 5, scale: [[-70, '-70'], [-50, '-50'], [-30, '-30']] },
    { kind: 'text', at: [R, 96], s: 'GATE LUFS', size: 2 },
    { kind: 'knob', key: 'rise_s', label: 'RISE', at: [L, 84], d: 12, min: 1, max: 30, log: true, step: 0.5, unit: 's', ticks: 4, scale: [[1, '1'], [3, '3'], [10, '10'], [30, '30']] },
    { kind: 'text', at: [L, 70], s: 'RISE s', size: 2 },
    { kind: 'knob', key: 'fall_s', label: 'FALL', at: [R, 84], d: 12, min: 1, max: 30, log: true, step: 0.5, unit: 's', ticks: 4, scale: [[1, '1'], [3, '3'], [10, '10'], [30, '30']] },
    { kind: 'text', at: [R, 70], s: 'FALL s', size: 2 },
    // the output against TARGET on the small square VU, the module's width
    { kind: 'vu', at: [C, 50], w: 40, h: 28, meter: 'vu', square: true },
    { kind: 'led', label: 'HOLD (a pause: the gain holds)', at: [L, 33], colour: 'amber', meter: 'hold' },
    { kind: 'text', at: [L, 27], s: 'HOLD', size: 2.2 },
    { kind: 'led', label: 'IN', at: [R, 40], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [R, 40], to: [R, 31] },
    { kind: 'push', key: 'insert', label: 'IN (lit: leveling)', at: [R, 31], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('LEV', [R, 31]),
  ],
};

/** Gives a loudness as the screen shows it (-23.0 LUFS). Why: the knob is coarse; the screen is exact. */
const lufs = (v: number) => `${v < 0 ? '-' : ' '}${Math.abs(v).toFixed(1)} LUFS`;
/** Gives the gain as the screen shows it (+6.5 dB, HOLD +6.5 in a pause, blank with no Tap). */
const gain = (m: Record<string, unknown> | null) => {
  const g = m?.gain_db;
  if (typeof g !== 'number') return '';
  const s = `${g > 0 ? '+' : g < 0 ? '-' : ' '}${Math.abs(g).toFixed(1)} dB`;
  return m?.hold ? `HLD${s.replace(' dB', '')}` : s;
};

/**
 * Makes an M406L face with id `id`; `labels` keeps the yellow labels (the rack's store, kept in the statebase).
 * Why: the LEVEL rack puts ten in its second rack.
 */
export function m406l(id: string, labels: TapeStore, rackBreak = false): InsertFace {
  return {
    id, label: 'LEVELER', groups: [], panel: PANEL, rackBreak,
    // The VU: how far the output is from TARGET (0 VU = on target); rests low with no programme.
    meters: (live) => (live ? { ...live.meters, vu: typeof live.meters.off_target_lu === 'number' ? live.meters.off_target_lu : -30 } : {}),
    html: (s: Record<string, Setting>) => ({
      // The user's name for the module (user, yellow = user label, 8 letters); blank shows the model.
      label: `<span class="lv-label" data-level-label="${id}" role="button" tabindex="0" title="Click: name it (8 letters)">${dotName(labels.text[id] || id, 8, 'lv-dm', 'yellow')}</span>`,
      target: dotName(lufs(+(s.target_lufs ?? -23)), 10, 'lv-dm'),
      gain: dotName('', 10, 'lv-dm').replace('<span class="dm-name', '<span data-ir-screen="gain" data-ir-cols="10" class="dm-name'),
    }),
    screens: (m) => ({ gain: gain(m) }),
  };
}
