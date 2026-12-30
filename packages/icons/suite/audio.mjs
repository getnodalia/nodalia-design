// Creator, sound: transport, tracks, mixing, effects and editing for the audio workstation.
import { H, L, P, ci, r4, rp, rr } from './kit.mjs';

const clip = rr(2.25, 4, 19.5, 16, 3);
/** A level bar standing on the bottom line. */
const bar = (x, top, w = 3.4) => rr(x, top, w, 21 - top, 1.2);

export default {
  // Transport and time.
  metronome: [P(rp([[8.6, 2.5, 1.6], [15.4, 2.5, 1.6], [20, 21.5, 1.8], [4, 21.5, 1.8]]), 'b', { tint: 'slate' }), L('M11.5 16.5L18.25 4', 'n', { tint: 'coral', w: 2.3 }), H('M6 17.25h12', { w: 1.4 })],
  'loop-region': [L('M7.5 4.25H3.75v15.5H7.5M16.5 4.25h3.75v15.5H16.5', 'b', { tint: 'slate', w: 2.6 }), P(rr(8.5, 8.75, 7, 6.5, 2), 'n', { tint: 'teal' })],
  follow: [L('M2.75 14h4.5M5 11.5L7.5 14 5 16.5M21.25 14h-4.5M19 11.5L16.5 14l2.5 2.5', 'b', { tint: 'slate', w: 2.2 }), L('M12 6v15.25', 'n', { tint: 'coral', w: 2.4 }), P(rp([[8, 2.25, 1], [16, 2.25, 1], [12, 7.5, 0.8]]), 'n', { tint: 'coral', g: 0 })],

  // Views.
  mixer: [L('M5 3v18M12 3v18M19 3v18', 'b', { tint: 'steel', w: 2 }), P(rr(2.25, 13, 5.5, 5, 1.6) + rr(16.25, 10.5, 5.5, 5, 1.6), 'b', { tint: 'slate' }), P(rr(9.25, 5.5, 5.5, 5, 1.6), 'n', { tint: 'violet' })],
  'piano-roll': [P(rr(2.25, 3, 5.75, 18, 1.6), 'b', { tint: 'slate' }), H(rr(2, 6.6, 3.4, 2.3, 0.6), { solid: true }), H(rr(2, 15.1, 3.4, 2.3, 0.6), { solid: true }), P(rr(10, 4, 8, 4, 1.4), 'n', { tint: 'violet' }), P(rr(13, 10, 8.75, 4, 1.4), 'b', { tint: 'slate' }), P(rr(10, 16, 7, 4, 1.4), 's', { tint: 'lilac' })],
  session: [P(rr(2.25, 2.25, 9, 9, 2.2), 'b', { tint: 'slate' }), P(rr(12.75, 2.25, 9, 9, 2.2), 'b', { tint: 'slate' }), P(rr(2.25, 12.75, 9, 9, 2.2), 'b', { tint: 'slate' }), P(rr(12.75, 12.75, 9, 9, 2.2), 'n', { tint: 'violet' }), H(rp([[15.4, 14.6, 0.5], [19.8, 17.25, 0.5], [15.4, 19.9, 0.5]]), { solid: true, node: true })],
  automation: [L('M3 18.25L8.75 8l6.5 7.25L21 5.5', 'b', { tint: 'slate', w: 2.4 }), P(ci(8.75, 8, 2.9), 'n', { tint: 'violet' }), P(ci(15.25, 15.25, 2.9), 'n', { tint: 'violet' })],

  // Instruments and tracks.
  piano: [P(rr(2.25, 3.5, 19.5, 17, 3), 'b', { tint: 'slate' }), H('M8.75 13v8M15.25 13v8', { w: 1.3 }), H(rr(6.6, 3, 4.3, 9.4, 1), { solid: true }), H(rr(13.1, 3, 4.3, 9.4, 1), { solid: true }), P(rr(13.6, 3.5, 3.3, 8.2, 1), 'n', { tint: 'violet', flush: true })],
  synth: [P(rr(2.25, 3, 19.5, 18, 3.5), 'b', { tint: 'slate' }), H('M5.25 9.75c1.4-3.4 2.9-3.4 4.4 0s3 3.4 4.4 0 2.9-3.4 4.6 0', { w: 1.7 }), P(ci(7.25, 16, 2.4) + ci(13, 16, 2.4), 's', { tint: 'steel' }), P(ci(18.25, 16.5, 2.4), 'n', { tint: 'coral' })],
  'drum-pads': [P(rr(2.25, 2.25, 5.5, 5.5, 1.4) + rr(9.25, 2.25, 5.5, 5.5, 1.4) + rr(16.25, 2.25, 5.5, 5.5, 1.4) + rr(2.25, 9.25, 5.5, 5.5, 1.4) + rr(16.25, 9.25, 5.5, 5.5, 1.4) + rr(2.25, 16.25, 5.5, 5.5, 1.4) + rr(9.25, 16.25, 5.5, 5.5, 1.4) + rr(16.25, 16.25, 5.5, 5.5, 1.4), 'b', { tint: 'slate' }), P(rr(9.25, 9.25, 5.5, 5.5, 1.4), 'n', { tint: 'coral' })],
  sampler: [P(clip, 'b', { tint: 'slate' }), H('M5.75 10.5v3M8.75 8v8M11.75 10v4M14.75 8.5v7M17.75 10.75v2.5', { w: 1.6 }), P(rr(15.75, 15.75, 6.5, 6.5, 2), 'n', { tint: 'violet' })],
  bus: [L('M2.75 5.5c6.5 0 6.5 6.5 12.5 6.5M2.75 18.5c6.5 0 6.5-6.5 12.5-6.5M2.75 12h12.5', 'b', { tint: 'slate', w: 2.2 }), P(ci(18.25, 12, 3.6), 'n', { tint: 'teal' })],
  'aux-send': [L('M2.75 18.25h18.5', 'b', { tint: 'slate', w: 2.6 }), L('M6.5 18.25C11 18.25 10.5 7 19.5 7M16 3.5L19.75 7 16 10.5', 'n', { tint: 'teal', w: 2.3 })],
  freeze: [L('M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9', 'b', { tint: 'sky', w: 2.2 }), P(ci(12, 12, 3), 'n', { tint: 'blue' })],

  // Editing clips and notes.
  'fade-in': [P(rp([[2.5, 21, 1.6], [19, 9, 1.6], [21.5, 9, 1.2], [21.5, 21, 1.6]]), 'b', { tint: 'slate' }), P(ci(19.25, 4.75, 2.75), 'n', { tint: 'teal' })],
  'fade-out': [P(rp([[2.5, 9, 1.2], [5, 9, 1.6], [21.5, 21, 1.6], [2.5, 21, 1.6]]), 'b', { tint: 'slate' }), P(ci(4.75, 4.75, 2.75), 'n', { tint: 'teal' })],
  crossfade: [L('M3 5.5c8 0 10 13 18 13', 'b', { tint: 'slate', w: 2.7 }), L('M3 18.5c8 0 10-13 18-13', 'n', { tint: 'teal', w: 2.7 })],
  glue: [P(r4(2.25, 6, 9, 12, 2.5, 0.6, 0.6, 2.5) + r4(12.75, 6, 9, 12, 0.6, 2.5, 2.5, 0.6), 'b', { tint: 'slate' }), P(rr(8.75, 8.75, 6.5, 6.5, 1.8), 'n', { tint: 'violet' })],
  'midi-clip': [P(clip, 'b', { tint: 'slate' }), H(rr(5, 7.5, 6.5, 2.6, 1.2) + rr(11, 11, 8, 2.6, 1.2), { solid: true }), H(rr(5, 14.25, 7.5, 3.6, 1.4), { solid: true }), P(rr(5.6, 14.75, 6.3, 2.6, 1.2), 'n', { tint: 'violet', flush: true })],
  quantize: [L('M4.5 3v18M12 3v18M19.5 3v18', 's', { tint: 'steel', w: 1.5 }), P(rr(12, 5.25, 7.5, 5, 1.5), 'n', { tint: 'violet' }), P(rr(4.5, 13.75, 7.5, 5, 1.5), 'b', { tint: 'slate' })],
  transpose: [P(ci(6.75, 17, 3.6), 'b', { tint: 'slate', g: 1 }), L('M9.3 17V4.5l3 1.8', 'b', { tint: 'slate', w: 2.2, g: 1 }), L('M18 4v16M15 7l3-3 3 3M15 17l3 3 3-3', 'n', { tint: 'violet', w: 2.3 })],
  velocity: [L('M5 20.75V9.5M12 20.75V13.5M19 20.75V6.5', 'b', { tint: 'slate', w: 2.4 }), P(ci(5, 7.5, 2.4), 'b', { tint: 'slate' }), P(ci(12, 11.5, 2.4), 's', { tint: 'steel' }), P(ci(19, 4.75, 2.6), 'n', { tint: 'coral' })],
  'time-stretch': [P(rr(7.5, 5, 9, 14, 2.4), 'b', { tint: 'slate' }), L('M5.25 12H2.25M4.25 9.5L1.75 12l2.5 2.5M18.75 12h3M19.75 9.5l2.5 2.5-2.5 2.5', 'n', { tint: 'amber', w: 2.1 })],
  'pitch-shift': [L('M3 10v4M7.25 5.5v13M11.5 8.5v7', 'b', { tint: 'slate', w: 2.4 }), L('M18 20V4.5M14.25 8.25L18 4.5l3.75 3.75', 'n', { tint: 'violet', w: 2.5 })],
  normalize: [L('M2.75 3.5h18.5M2.75 20.5h18.5', 'n', { tint: 'teal', w: 1.8 }), L('M5.5 10.5v3M9.75 7.25v9.5M14 8.75v6.5M18.25 10v4', 'b', { tint: 'slate', w: 2.4 })],
  meter: [P(bar(3.25, 10) + bar(9, 5.5), 'b', { tint: 'slate' }), P(bar(14.75, 10), 's', { tint: 'steel' }), P(rr(14.75, 3, 3.4, 4.5, 1.2) + rr(19, 3, 2.75, 4.5, 1), 'n', { tint: 'coral' }), P(rr(19, 9, 2.75, 12, 1), 's', { tint: 'steel' })],

  // Effects.
  knob: [P(ci(12, 12, 7.5), 'b', { tint: 'slate' }), L('M4.25 21l1.1-1.1M19.75 21l-1.1-1.1', 's', { tint: 'steel', w: 2 }), L('M12 12l5.6-5.6', 'n', { tint: 'coral', w: 2.8 })],
  equalizer: [L('M2.5 15.5c3.5 0 3.5-8.25 7-8.25s3.5 8.25 6.5 8.25c2.6 0 2.6-4 5.5-4', 'b', { tint: 'slate', w: 2.4 }), P(ci(9.5, 7.25, 3.2), 'n', { tint: 'violet' })],
  compressor: [L('M3.5 20.5L11 13c1.3-1.3 2.6-2 4.5-2.4l5-1', 'b', { tint: 'slate', w: 2.6 }), L('M3.5 3.5v17h17', 's', { tint: 'steel', w: 1.6 }), P(ci(12.75, 11.75, 3), 'n', { tint: 'coral' })],
  limiter: [P(rr(2.75, 12, 3.2, 9, 1.2) + rr(8, 10, 3.2, 11, 1.2) + rr(13.25, 13, 3.2, 8, 1.2) + rr(18.5, 10, 3.2, 11, 1.2), 'b', { tint: 'slate' }), L('M2.75 5h18.5', 'n', { tint: 'red', w: 2.4 })],
  gate: [L('M2.75 19.5h5.5V6h7.5v13.5h5.5', 'b', { tint: 'slate', w: 2.6 }), P(ci(12, 12.75, 2.5), 'n', { tint: 'teal' })],
  reverb: [P(ci(4.75, 12, 3), 'n', { tint: 'violet' }), L('M10 7.75a6 6 0 0 1 0 8.5', 'b', { tint: 'slate', w: 2.4 }), L('M13.75 5a10 10 0 0 1 0 14', 's', { tint: 'steel', w: 2.1 }), L('M17.5 2.75a13.5 13.5 0 0 1 0 18.5', 's', { tint: 'steel', w: 1.8 })],
  delay: [P(rr(2.25, 3.5, 4.75, 17, 1.6), 'n', { tint: 'violet' }), P(rr(9, 6.5, 4.25, 11, 1.5), 'b', { tint: 'slate' }), P(rr(15, 8.5, 3.25, 7, 1.3), 's', { tint: 'steel' }), P(rr(20, 10.25, 1.9, 3.5, 0.9), 's', { tint: 'steel' })],
  chorus: [L('M2.75 9c2.8-5 6.2-5 9.25 0s6.45 5 9.25 0', 'b', { tint: 'slate', w: 2.5 }), L('M2.75 16.5c2.8-5 6.2-5 9.25 0s6.45 5 9.25 0', 'n', { tint: 'violet', w: 2.5 })],
  phaser: [L('M2.5 7h2.75c1.75 0 1.5 9.5 3.25 9.5S10 7 12 7s1.75 9.5 3.5 9.5S17 7 18.75 7h2.75', 'b', { tint: 'slate', w: 2.2 }), P(ci(12, 19.5, 2.4), 'n', { tint: 'violet' })],
  'auto-filter': [L('M2.5 9.5h9c2.7 0 4 .7 5.2 3l4.55 8', 'b', { tint: 'slate', w: 2.6 }), P(ci(13.25, 9.75, 3.4), 'n', { tint: 'coral' })],
  tremolo: [L('M3.25 10v4M7.6 5.5v13M16.4 5.5v13M20.75 10v4', 'b', { tint: 'slate', w: 2.4 }), L('M12 9v6', 'n', { tint: 'coral', w: 2.8 })],
  bitcrusher: [L('M3 20.5v-5h4.5V11H12v4.25h4.5V6h2.5', 'b', { tint: 'slate', w: 2.4 }), P(ci(20, 6, 2.75), 'n', { tint: 'amber' })],
  saturator: [L('M2.75 14c1.4-4.8 2.4-6 4-6h3c1.8 0 1.6 11 4.5 11h3c1.6 0 2.6-1.2 4-6', 'b', { tint: 'slate', w: 2.4 }), L('M3 3.75h18', 'n', { tint: 'coral', w: 2 })],
  utility: [P(rr(2.25, 5, 19.5, 6, 3), 'b', { tint: 'slate' }), P(rr(2.25, 13, 19.5, 6, 3), 's', { tint: 'steel' }), H(ci(16.5, 8, 2), { solid: true }), P(ci(16.5, 8, 1.6), 'n', { tint: 'teal', flush: true })],
};
