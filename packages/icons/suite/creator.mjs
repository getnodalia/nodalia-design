// Creator: drawing, painting, retouching and editing.
import { H, L, P, TILT, ci, r4, rp, rr } from './kit.mjs';

/** A sheet lying flat, seen from above and in front. */
const sheet = (y, half = 5) => rp([[12, y - half, 1.4], [21.75, y, 0.9], [12, y + half, 1.4], [2.25, y, 0.9]]);

/** An anchor point: a small square, its middle at `x`, `y`. */
const anchor = (x, y, side = 5.5) => rr(x - side / 2, y - side / 2, side, side, 1.3);
const plus = (x, y, r) => `M${x} ${y - r}v${2 * r}M${x - r} ${y}h${2 * r}`;
/** A diamond, the mark of a keyframe. */
const diamond = (x, y, r, round = 1.4) => rp([[x, y - r, round], [x + r, y, round], [x, y + r, round], [x - r, y, round]]);
/** Two shapes that cross: the pathfinder tools start from them. */
const SQUARE = rr(2.25, 2.25, 13, 13, 2.6);
const OTHER = rr(8.75, 8.75, 13, 13, 2.6);
const CROSS = rr(8.75, 8.75, 6.5, 6.5, 0.8);
/** The nib of the pen, for the tools that add to or take from a path. */
const NIB = [
  P('M12 21.6 7 13.4c-.5-.8-.6-1.6-.3-2.5l1.7-5.6h7.2l1.7 5.6c.3.9.2 1.7-.3 2.5z', 'b', { turn: 45, tint: 'violet' }),
  H('M12 23V13.6', { turn: 45, w: 1.3 }),
  P(rr(7.7, 0.2, 8.6, 3.7, 1.2), 'b', { turn: 45, tint: 'slate' }),
];
/** Arrowheads out of the middle, `r` from it. */
const four = (r = 9, h = 2.9) => `M12 ${12 - r}v${2 * r}M${12 - r} 12h${2 * r}M${12 - h} ${12 - r + h}L12 ${12 - r}l${h} ${h}M${12 - h} ${12 + r - h}L12 ${12 + r}l${h} ${-h}M${12 - r + h} ${12 - h}L${12 - r} 12l${h} ${h}M${12 + r - h} ${12 - h}L${12 + r} 12l${-h} ${h}`;

export default {
  select: [
    P(rp([[3, 2.75, 1.5], [19.5, 9.6, 1.5], [12.2, 12.2, 1.4], [9.6, 19.5, 1.5]]), 'b', { tint: 'slate' }),
    P(rr(15.75, 15.75, 5.75, 5.75, 1.4), 'n', { tint: 'coral' }),
  ],
  pen: [
    P('M12 24.2 6.2 14.6c-.5-.8-.6-1.6-.3-2.5L7.9 5.5h8.2l2 6.6c.3.9.2 1.7-.3 2.5z', 'b', { ...TILT, tint: 'violet' }),
    H('M12 25V14.5', { ...TILT, w: 1.4 }),
    H(ci(12, 13, 1.9), { ...TILT, solid: true }),
    P(rr(7.4, -.8, 9.2, 4.8, 1.3), 'n', { ...TILT, tint: 'amber' }),
  ],
  brush: [
    P('M10.3-.6c.1-2.3 3.3-2.3 3.4 0l1.1 11.9H9.2z', 'b', { ...TILT, tint: 'slate' }),
    P('M9 12.8h6c1.7 2.9 1.6 6.1-.3 8.3-1.2 1.4-2.9 2.3-5.3 2.7.7-1.2.8-2.3.2-3.7C8.5 17.6 7.8 15.3 9 12.8z', 'n', { ...TILT, tint: 'coral' }),
  ],
  eraser: [
    P(r4(7, -1.2, 10, 13.7, 2.2, 2.2, .7, .7), 'b', { ...TILT, tint: 'violet' }),
    P(r4(7, 14, 10, 8, .7, .7, 2.4, 2.4), 'n', { ...TILT, tint: 'rose' }),
    L('M15 21.2h6'),
  ],
  crop: [
    L('M6.5 2.25V14.5a3 3 0 0 0 3 3H21.75', 'b', { w: 3, tint: 'slate' }),
    L('M17.5 21.75V9.5a3 3 0 0 0-3-3H2.25', 'n', { w: 3, tint: 'teal' }),
  ],
  eyedropper: [
    P(rr(8.9, -1.8, 6.2, 8.4, 3), 'b', { ...TILT, g: 1, tint: 'slate' }),
    P(rr(6.7, 5.3, 10.6, 3.5, 1.4), 'b', { ...TILT, g: 1, tint: 'slate' }),
    P('M9.1 10.3h5.8v7.5c0 .7-.2 1.2-.6 1.7L12 24.2l-2.3-4.7c-.4-.5-.6-1-.6-1.7z', 'n', { ...TILT, tint: 'teal' }),
  ],
  layers: [
    P(sheet(16.75), 's', { tint: 'lilac' }),
    P(sheet(12.25), 'b', { tint: 'violet' }),
    P(sheet(7.5, 5.25), 'n', { tint: 'coral' }),
  ],
  'clip-mask': [
    P(rr(2.25, 3.75, 19.5, 16.5, 4), 'b', { tint: 'slate' }),
    H(ci(12, 12, 5.6), { solid: true }),
    P('M12 7.9a4.1 4.1 0 0 1 0 8.2z', 'n', { tint: 'amber', flush: true }),
  ],
  text: [
    L('M3.25 7.5V4.75H14V7.5M8.625 4.75v14.5M6.25 19.25H11', 'b', { tint: 'slate' }),
    P(rr(17.6, 2.25, 3, 19.5, 1.5), 'n', { tint: 'coral' }),
  ],
  'shape-builder': [
    P(rr(2.25, 2.25, 13.25, 13.25, 3), 'b', { tint: 'sky' }),
    P(ci(15, 15, 6.75), 'b', { tint: 'lilac', g: 0 }),
    P('M15.5 8.27V12.5a3 3 0 0 1-3 3H8.27A6.75 6.75 0 0 1 15.5 8.27z', 'n', { tint: 'violet' }),
  ],
  palette: [
    P('M12 2.25a9.75 9.75 0 1 0 0 19.5c1.9 0 2.7-1.4 2.1-3-.8-2 .4-3.7 2.5-3.7h1.7c2.2 0 3.45-1.4 3.45-3.6C21.75 6.1 17.4 2.25 12 2.25z', 'b', { tint: 'slate' }),
    H(ci(7, 13.25, 1.55), { solid: true, tint: 'teal' }),
    H(ci(8.9, 7.9, 1.55), { solid: true, tint: 'amber' }),
    P(ci(15.3, 7.9, 2.1), 'n', { tint: 'coral' }),
  ],
  timeline: [
    P(rr(2.25, 6, 19.5, 6, 1.7), 'b', { tint: 'sky' }),
    P(rr(5, 14, 16.75, 6, 1.7), 's', { tint: 'lilac' }),
    P('M10.6 1.75h5.8c.5 0 .9.4.9.9v2.2c0 .3-.1.5-.3.7l-2.2 2.3v13.2a1.3 1.3 0 0 1-2.6 0V7.85L10 5.55a1 1 0 0 1-.3-.7v-2.2c0-.5.4-.9.9-.9z', 'n', { tint: 'coral' }),
  ],
  // Moving about and shaping.
  move: [L(four(), 'b', { tint: 'slate', w: 2.4 }), P(rr(8.75, 8.75, 6.5, 6.5, 1.8), 'n', { tint: 'violet' })],
  hand: [P('M7.75 12.25V5.5a1.5 1.5 0 0 1 3 0v4h.75V3.25a1.5 1.5 0 0 1 3 0V9.5h.75V4.5a1.5 1.5 0 0 1 3 0v5.75h.75V7.5a1.5 1.5 0 0 1 3 0v4.75c0 2-.6 3.7-1.7 4.9H9.3c-.8-.5-1.5-1.2-2.1-2.1l-3.6-5.4c-.6-.9-.3-1.8.4-2.3.8-.5 1.7-.2 2.3.5z', 'b', { tint: 'peach' }), P(rr(8.5, 18.5, 11.5, 4, 1.5), 'n', { tint: 'blue' })],
  pan: [L('M12 3v18M3 12h18', 'b', { tint: 'slate', w: 2.4 }), P(rp([[12, 1.2, 1], [15.7, 6, 1], [8.3, 6, 1]]) + rp([[12, 22.8, 1], [8.3, 18, 1], [15.7, 18, 1]]) + rp([[1.2, 12, 1], [6, 8.3, 1], [6, 15.7, 1]]) + rp([[22.8, 12, 1], [18, 15.7, 1], [18, 8.3, 1]]), 'n', { tint: 'violet', g: 0 })],
  orbit: [P(ci(12, 12, 5.25), 'b', { tint: 'slate' }), L('M18.9 8.6c2.2.8 3.1 1.9 2.5 3-.9 1.9-5.8 3.7-11 4-4.5.3-7.7-.6-7.9-2.2-.1-1 .9-2.2 2.8-3.3', 'n', { tint: 'violet', w: 2.1, turn: -20 })],
  region: [L(rr(3.25, 3.25, 17.5, 17.5, 3), 'b', { tint: 'steel', w: 2.2, dash: [2.2, 3.6] }), P(rr(8, 8, 8, 8, 2), 'n', { tint: 'violet' })],
  'live-select': [P(rp([[2.5, 2.75, 1.4], [16.5, 8.5, 1.4], [10.3, 10.7, 1.3], [8.2, 17, 1.4]]), 'b', { tint: 'slate' }), P(ci(17, 17, 4.75), 'n', { tint: 'violet' })],
  'group-select': [P(rp([[2.25, 2.5, 1.4], [15, 7.7, 1.4], [9.4, 9.7, 1.3], [7.4, 15.5, 1.4]]), 'b', { tint: 'slate' }), P(rr(11.5, 13, 4.5, 4.5, 1.2), 's', { tint: 'lilac' }), P(rr(16.8, 16.8, 5, 5, 1.3), 'n', { tint: 'violet' })],
  scale: [P(rr(2.25, 12.5, 9.25, 9.25, 2.4), 'b', { tint: 'slate' }), L('M12.75 11.25l7.5-7.5M13.75 3.5h6.75v6.75', 'n', { tint: 'violet', w: 2.7 })],
  shear: [P(rp([[8, 4.5, 2], [22.3, 4.5, 2], [16, 19.5, 2], [1.7, 19.5, 2]]), 'b', { tint: 'slate' }), P(rp([[8, 4.5, 2], [22.3, 4.5, 2], [20.4, 9, 0.8], [6.1, 9, 0.8]]), 'n', { tint: 'violet' })],
  reshape: [L('M3.5 18.5c1-7 4-10.5 8.5-10.5s7.5 3.5 8.5 10.5', 'b', { tint: 'slate' }), P(anchor(12, 7.75), 'n', { tint: 'coral' })],
  resize: [L('M3.5 9.5V20.5H14.5', 'b', { tint: 'slate', w: 2.7 }), L('M9 15L20 4M13 3.75h7.25V11', 'n', { tint: 'violet', w: 2.7 })],
  width: [P('M2 12.25c4.5 0 6-6.5 10-6.5s5.5 6.5 10 6.5', 'b', { tint: 'slate', g: 1 }), P('M2 13.75c4.5 0 6 5.5 10 5.5s5.5-5.5 10-5.5z', 's', { tint: 'steel' }), P(anchor(12, 5, 5), 'n', { tint: 'coral' })],
  warp: [P('M4.5 3.25c5 2.2 10 2.2 15 0 1.2-.5 2.3.7 1.7 1.9-2 4.6-2 9.1 0 13.7.6 1.2-.5 2.4-1.7 1.9-5-2.2-10-2.2-15 0-1.2.5-2.3-.7-1.7-1.9 2-4.6 2-9.1 0-13.7-.6-1.2.5-2.4 1.7-1.9z', 'b', { tint: 'slate' }), P(ci(12, 12, 3), 'n', { tint: 'violet' })],
  twirl: [L('M12 3.5c4 0 5.5 3 4.5 5.5M20.5 12c0 4-3 5.5-5.5 4.5M12 20.5c-4 0-5.5-3-4.5-5.5M3.5 12c0-4 3-5.5 5.5-4.5', 'b', { tint: 'slate' }), P(ci(12, 12, 3.2), 'n', { tint: 'violet' })],
  pucker: [P('M12 2.25c.9 5.5 3.25 8.85 9.75 9.75-6.5.9-8.85 4.25-9.75 9.75-.9-5.5-3.25-8.85-9.75-9.75 6.5-.9 8.85-4.25 9.75-9.75z', 'b', { tint: 'slate' }), P(ci(12, 12, 2), 'n', { tint: 'violet' })],
  bloat: [P(ci(12, 6.25, 4) + ci(12, 17.75, 4) + ci(6.25, 12, 4) + ci(17.75, 12, 4), 'b', { tint: 'slate' }), P(ci(12, 12, 2.8), 'n', { tint: 'violet' })],
  perspective: [P(rp([[2.5, 6.5, 1.6], [11.25, 3, 1.2], [11.25, 21, 1.2], [2.5, 17.5, 1.6]]), 'b', { tint: 'slate' }), P(rp([[12.75, 3, 1.2], [21.5, 6.5, 1.6], [21.5, 17.5, 1.6], [12.75, 21, 1.2]]), 'n', { tint: 'violet' })],
  'puppet-warp': [L('M5 5.25l7 6.75 7-3.5M12 12l-1.5 7.5', 'b', { tint: 'slate', w: 2.5, g: 1 }), P(ci(5, 5, 2.7) + ci(19.2, 8.3, 2.7) + ci(10.3, 19.3, 2.7), 'b', { tint: 'slate', g: 1 }), P(ci(12, 12, 3.6), 'n', { tint: 'coral' })],
  bone: [P('M4.6 2.3a3.1 3.1 0 0 1 4.7 2.2c0 .9.3 1.6.9 2.2l7.1 7.1c.6.6 1.3.9 2.2.9a3.1 3.1 0 0 1 1.2 5.9 3.1 3.1 0 0 1-6-.8c0-.9-.3-1.6-.9-2.2l-7.1-7.1c-.6-.6-1.3-.9-2.2-.9a3.1 3.1 0 0 1-1.2-5.9c.5-.6.8-1 1.3-1.4z', 'b', { tint: 'slate' }), P(ci(18, 5.75, 3), 'n', { tint: 'coral' })],
  blend: [P(ci(6.5, 7, 4.3), 'b', { tint: 'slate' }), P(ci(11.5, 11.8, 4.3), 's', { tint: 'lilac' }), P(ci(16.9, 16.9, 4.8), 'n', { tint: 'violet' })],
  slice: [P(rr(2.25, 2.25, 19.5, 19.5, 3), 'b', { tint: 'slate' }), H('M1 15.5h22M15.5 1v14.5', { w: 1.5 }), H(rr(0, 0, 14.75, 14.75, 0.1), { solid: true }), P(rr(2.25, 2.25, 12.5, 12.5, 2.4), 'n', { tint: 'violet', flush: true })],
  knife: [P('M15.4.9c1.1 4.7.9 9.3-.9 14.1H8.7V2.9c0-1.1.6-1.8 1.7-2z', 'n', { turn: 45, tint: 'steel' }), P(rr(8.7, 16.5, 6, 8, 2), 'b', { turn: 45, tint: 'slate' })],

  // Paths and points.
  'pen-add': [...NIB, L(plus(18.25, 18.25, 3.3), 'n', { tint: 'green', w: 2.5 })],
  'pen-remove': [...NIB, L('M14.95 18.25h6.6', 'n', { tint: 'red', w: 2.5 })],
  'anchor-point': [L('M4 20C4 11 11 4 20 4', 'b', { tint: 'slate' }), P(anchor(4.9, 19.1, 5.3), 'b', { tint: 'slate' }), P(anchor(18.7, 5.3, 6.1), 'n', { tint: 'coral' })],
  'anchor-smooth': [P('M3 21.25a1.4 1.4 0 0 1-1.4-1.6C2.7 14.6 5 11.9 8.25 10.9c.6-.2 1 .1 1 .7v1.5c0 .5-.2.8-.7 1C6.6 15 5.2 17 4.5 20.2c-.2.7-.7 1.05-1.5 1.05zM21 21.25a1.4 1.4 0 0 0 1.4-1.6c-1.1-5.05-3.4-7.75-6.65-8.75-.6-.2-1 .1-1 .7v1.5c0 .5.2.8.7 1 1.95.9 3.35 2.9 4.05 6.1.2.7.7 1.05 1.5 1.05z', 'b', { tint: 'slate' }), L('M3.25 6.5h17.5', 'n', { tint: 'violet', w: 1.7, g: 1 }), P(rr(9, 3.5, 6, 6, 1.4) + ci(3.6, 6.5, 2.1) + ci(20.4, 6.5, 2.1), 'n', { tint: 'violet', g: 1 })],
  curvature: [L('M4 18.5C5 11 9.5 6 20 5', 'b', { tint: 'slate' }), P(ci(16.5, 16.5, 4.5), 'n', { tint: 'coral' })],
  bezier: [L('M6.5 18.5C16 18.5 8 5.5 17.5 5.5', 'b', { tint: 'slate' }), P(anchor(4.9, 18.5, 5.3), 'n', { tint: 'coral' }), P(anchor(19.1, 5.5, 5.3), 'n', { tint: 'coral' })],
  smooth: [L('M3 8.5c2.5-4.5 5-4.5 7.5 0s5 4.5 10 0', 'b', { tint: 'slate' }), L('M3.5 17.25c5.5-2 11.5-2 17 0', 'n', { tint: 'violet', w: 2.9 })],
  'smooth-path': [L('M3.25 18l4-10 4 7 3.5-9.5', 'b', { tint: 'steel', w: 2 }), L('M8.5 20.5c6-.5 10-4.5 12-12', 'n', { tint: 'violet', w: 2.9 })],
  'path-eraser': [L('M3.25 19.5C3.25 12 6.5 6.5 13 4', 'b', { tint: 'slate' }), P(r4(12.9, 7, 7, 11, 1.8, 1.8, 1.8, 1.8), 'n', { turn: 45, tint: 'rose' })],
  join: [L('M3.5 19.5L9.7 8.3M14.3 8.3l6.2 11.2', 'b', { tint: 'slate' }), P(ci(12, 5.5, 3.2), 'n', { tint: 'coral' })],
  offset: [P(rr(7.25, 7.25, 9.5, 9.5, 2.2), 'b', { tint: 'slate' }), L(rr(3, 3, 18, 18, 4.5), 'n', { tint: 'violet', w: 2 })],
  'objects-on-path': [L('M3 18.5c3.5-8 14.5-8 18 0', 'b', { tint: 'steel', w: 2.2 }), P(rr(2.25, 7.5, 5.5, 5.5, 1.5), 'b', { tint: 'slate' }), P(rr(9.25, 4, 5.5, 5.5, 1.5), 'n', { tint: 'violet' }), P(rr(16.25, 7.5, 5.5, 5.5, 1.5), 'b', { tint: 'slate' })],
  'pathfinder-minus-front': [P(SQUARE, 'n', { tint: 'violet' }), P(OTHER, 's', { tint: 'steel' })],
  'pathfinder-minus-back': [P(OTHER, 'n', { tint: 'violet' }), P(SQUARE, 's', { tint: 'steel' })],
  'pathfinder-intersect': [P(SQUARE, 'b', { tint: 'slate', g: 1 }), P(OTHER, 'b', { tint: 'slate', g: 1 }), P(CROSS, 'n', { tint: 'violet' })],
  'pathfinder-exclude': [P(SQUARE, 'n', { tint: 'violet', g: 1 }), P(OTHER, 'n', { tint: 'violet', g: 1 }), H(CROSS, { solid: true, node: true })],
  'pathfinder-divide': [P(SQUARE, 'b', { tint: 'slate', g: 1 }), P(OTHER, 's', { tint: 'steel' }), P(CROSS, 'n', { tint: 'violet' })],
  'pathfinder-trim': [P(SQUARE, 'b', { tint: 'slate' }), P(OTHER, 'n', { tint: 'violet' })],

  // Shapes.
  rectangle: [P(rr(2.25, 4.5, 19.5, 15, 1.5), 'b', { tint: 'slate' }), P(rr(17, 14.75, 6, 6, 1.5), 'n', { tint: 'coral' })],
  'rounded-rectangle': [P(rr(2.25, 4.5, 19.5, 15, 5.5), 'b', { tint: 'slate' }), P(ci(18.25, 17, 3), 'n', { tint: 'coral' })],
  ellipse: [P(ci(11.5, 11.5, 9.25), 'b', { tint: 'slate' }), P(rr(15.5, 15.5, 6, 6, 1.5), 'n', { tint: 'coral' })],
  polygon: [P(rp([[12, 2, 1.8], [21.5, 9, 1.8], [18, 20.5, 1.8], [6, 20.5, 1.8], [2.5, 9, 1.8]]), 'b', { tint: 'slate' }), P(ci(18, 18.5, 3), 'n', { tint: 'coral' })],
  triangle: [P(rp([[12, 2, 2], [22.75, 20.5, 2], [1.25, 20.5, 2]]), 'b', { tint: 'slate' }), P(ci(19.25, 18.5, 3), 'n', { tint: 'coral' })],
  arc: [L('M3.75 17.5a8.25 8.25 0 0 1 16.5 0', 'b', { tint: 'slate', w: 3.2 }), P(ci(12, 17.5, 2.7), 'n', { tint: 'coral' })],
  spiral: [L('M20.5 12a8.5 8.5 0 1 1-8.5-8.5c3.9 0 5.75 2.5 5.75 5.25 0 3.5-2.5 5.5-5.25 5.5', 'b', { tint: 'slate' }), P(ci(11.3, 11.3, 2.6), 'n', { tint: 'coral' })],
  polyline: [L('M4 18.5L9 6l6 9 5-10', 'b', { tint: 'slate' }), P(anchor(15, 15.5, 5.3), 'n', { tint: 'coral' })],
  spline: [L('M3.5 17.5C6 4 10 4 12 12s6 8 8.5-5.5', 'b', { tint: 'slate' }), P(ci(12, 12, 3.2), 'n', { tint: 'coral' })],
  grid: [P(rr(2.25, 2.25, 9, 9, 2), 'b', { tint: 'slate' }), P(rr(12.75, 2.25, 9, 9, 2), 'b', { tint: 'slate' }), P(rr(2.25, 12.75, 9, 9, 2), 'b', { tint: 'slate' }), P(rr(12.75, 12.75, 9, 9, 2), 'n', { tint: 'violet' })],
  artboard: [L('M6.5 2.75v18.5M17.5 2.75v18.5M2.75 6.5h18.5M2.75 17.5h18.5', 'b', { tint: 'slate', w: 2.2, g: 1 }), H(rr(7.6, 7.6, 8.8, 8.8, 0.1), { solid: true }), P(rr(9, 9, 6, 6, 1.2), 'n', { tint: 'violet', flush: true })],
  frame: [L(rr(3.5, 3.5, 17, 17, 2.5), 'b', { tint: 'slate', w: 2.5 }), L('M8.5 8.5l7 7M15.5 8.5l-7 7', 'n', { tint: 'violet', w: 2.2 })],

  // Colour and light.
  gradient: [P(r4(2.25, 3, 8, 18, 3, 0.6, 0.6, 3), 'b', { tint: 'slate' }), P(rr(11.75, 3, 4, 18, 0.6), 's', { tint: 'lilac' }), P(r4(17.25, 3, 4.5, 18, 0.6, 2.7, 2.7, 0.6), 'n', { tint: 'violet' })],
  'gradient-radial': [L(ci(12, 12, 8.6), 'b', { tint: 'slate', w: 2.3 }), L(ci(12, 12, 5.2), 's', { tint: 'lilac', w: 2 }), P(ci(12, 12, 2.5), 'n', { tint: 'violet' })],
  'mesh-gradient': [P(rr(2.25, 2.25, 19.5, 19.5, 3.5), 'b', { tint: 'slate' }), H('M1 9c7-2.5 15 2.5 22 0M9 1c-2.5 7 2.5 15 0 22', { w: 1.5 }), P(ci(9, 9.2, 3), 'n', { tint: 'coral' })],
  opacity: [P('M12 2.25a9.75 9.75 0 0 0 0 19.5z', 'b', { tint: 'slate' }), P('M13.5 2.35c.9.15 1.8.4 2.6.75v17.8c-.8.35-1.7.6-2.6.75z', 's', { tint: 'lilac' }), P('M17.6 3.95a9.75 9.75 0 0 1 0 16.1z', 'n', { tint: 'violet' })],
  exposure: [P(rr(2.25, 2.25, 19.5, 19.5, 4), 'b', { tint: 'slate' }), H('M5.5 8h5M13.5 16h5', { w: 1.8 }), H('M8 5.5v5', { w: 1.8 }), L('M5.75 18.25l12.5-12.5', 'n', { tint: 'amber', w: 1.7 })],
  sun: [L('M12 2.75v2M12 19.25v2M2.75 12h2M19.25 12h2M5.5 5.5l1.3 1.3M17.2 17.2l1.3 1.3M5.5 18.5l1.3-1.3M17.2 6.8l1.3-1.3', 'b', { tint: 'slate', w: 2.5 }), P(ci(12, 12, 4.6), 'n', { tint: 'amber' })],
  mountain: [P(rp([[8.7, 4.5, 1.8], [18.2, 20.5, 1.7], [-0.2, 20.5, 1.7]]), 'b', { tint: 'slate' }), P(rp([[16.6, 9.5, 1.6], [24, 20.5, 1.6], [9.8, 20.5, 1.6]]), 'n', { tint: 'green' })],
  cloud: [P('M7 20a5.25 5.25 0 0 1-.6-10.45A6.75 6.75 0 0 1 19.3 10.9 4.6 4.6 0 0 1 17.75 20z', 'b', { tint: 'sky' }), P(ci(18, 6, 3.75), 'n', { tint: 'amber' })],
  droplet: [P('M9.1 2.9c.5-.7 1.5-.7 2 0 3.5 4.3 5.9 7.9 5.9 11.35a6.9 6.9 0 0 1-13.8 0c0-3.45 2.4-7.05 5.9-11.35z', 'b', { tint: 'blue' }), P('M18.3 13.2c.4-.5 1-.5 1.4 0 1.5 1.9 2.55 3.5 2.55 5.05a3.25 3.25 0 0 1-6.5 0c0-1.55 1.05-3.15 2.55-5.05z', 'n', { tint: 'sky' })],

  // Text.
  'type-path': [L('M8 13.25L11.4 3.7c.2-.6 1-.6 1.2 0L16 13.25M9.2 10h5.6', 'b', { tint: 'slate', w: 2.3 }), L('M3 20.25c4.5-5 13.5-5 18 0', 'n', { tint: 'violet', w: 2.4 })],
  'type-vertical': [L('M3.25 7V4.5H13V7M8.125 4.5v14.75M5.75 19.25h4.75', 'b', { tint: 'slate', w: 2.4 }), L('M18.5 4v15.5M15.4 16.5l3.1 3.2 3.1-3.2', 'n', { tint: 'violet', w: 2.3 })],
  'touch-type': [L('M7.5 14.5l3.9-9.6c.2-.5 1-.5 1.2 0l3.9 9.6M9 11.25h6', 'b', { tint: 'slate', w: 2.3 }), P(rr(2.25, 18, 4, 4, 1.1) + rr(17.75, 18, 4, 4, 1.1) + rr(2.25, 2.25, 4, 4, 1.1), 's', { tint: 'steel' }), P(ci(19.25, 4.75, 2.7), 'n', { tint: 'coral' })],
  glyphs: [P(rr(2.25, 2.25, 9, 9, 2.2), 'b', { tint: 'slate' }), H('M4.9 9L6.75 4.7 8.6 9', { w: 1.3 }), P(rr(12.75, 2.25, 9, 9, 2.2), 'b', { tint: 'slate' }), P(rr(2.25, 12.75, 9, 9, 2.2), 'b', { tint: 'slate' }), P(rr(12.75, 12.75, 9, 9, 2.2), 'n', { tint: 'violet' }), H('M15.3 19.2c-1-3 .4-4.3 1.95-4.3s2.95 1.3 1.95 4.3', { w: 1.3, node: true })],

  // Measuring and marking.
  measure: [P(rr(0.5, 7.75, 23, 8.5, 1.9), 'b', { turn: -45, tint: 'slate' }), H('M5 16.5v-4M9.7 16.5v-3M14.3 16.5v-4', { turn: -45, w: 1.5 }), P(ci(18.2, 18.2, 3), 'n', { tint: 'coral' })],
  angle: [L('M20.5 19.5H4L16.5 4.5', 'b', { tint: 'slate' }), L('M13.5 15.9a8 8 0 0 0-2.3-4.7', 'n', { tint: 'coral', w: 2.3 })],
  marker: [P('M12 2.25a7.25 7.25 0 0 1 7.25 7.25c0 4.3-3 8-5.9 11.5a1.75 1.75 0 0 1-2.7 0c-2.9-3.5-5.9-7.2-5.9-11.5A7.25 7.25 0 0 1 12 2.25z', 'b', { tint: 'slate' }), P(ci(12, 9.5, 2.2), 'n', { tint: 'coral' })],
  magnet: [P('M2.75 13.9V9.75h5.5v4a3.75 3.75 0 0 0 7.5 0v-4h5.5v4.15a9.25 9.25 0 0 1-18.5 0z', 'b', { tint: 'slate' }), P(r4(2.75, 3, 5.5, 5.25, 1.4, 1.4, 0.3, 0.3) + r4(15.75, 3, 5.5, 5.25, 1.4, 1.4, 0.3, 0.3), 'n', { tint: 'coral' })],
  library: [P(rr(2.25, 2.75, 5, 18.5, 1.5), 'b', { tint: 'slate' }), P(rr(8.75, 2.75, 5, 18.5, 1.5), 's', { tint: 'lilac' }), P(rr(15.3, 4.2, 4.7, 17.2, 1.4), 'n', { tint: 'violet', turn: -12 })],
  import: [L('M3.5 14.5V18a2.5 2.5 0 0 0 2.5 2.5h12a2.5 2.5 0 0 0 2.5-2.5v-3.5', 'b', { tint: 'slate', w: 2.7 }), L('M12 3v11.5M7.75 10.5L12 14.75l4.25-4.25', 'n', { tint: 'green', w: 2.7 })],
  navigator: [P(ci(12, 12, 9.75), 'b', { tint: 'slate' }), P(rp([[17.5, 6.5, 1.1], [13.8, 13.8, 0.5], [6.5, 17.5, 1.1], [10.2, 10.2, 0.5]]), 'n', { tint: 'coral' })],
  workspace: [P(r4(2.25, 3, 5, 18, 2.6, 0.8, 0.8, 2.6), 'b', { tint: 'slate' }), P(rr(8.75, 3, 6.5, 18, 0.8), 'n', { tint: 'violet' }), P(r4(16.75, 3, 5, 8.25, 0.8, 2.6, 0.8, 0.8), 'b', { tint: 'slate' }), P(r4(16.75, 12.75, 5, 8.25, 0.8, 0.8, 2.6, 0.8), 'b', { tint: 'slate' })],
  key: [L(ci(7.5, 15.75, 4.25), 'n', { tint: 'amber', w: 2.7, g: 1 }), L('M10.5 12.5L20 3.5M16 7.5l3.25 3.25', 'b', { tint: 'slate', w: 2.7, g: 0 })],

  // Video and animation.
  keyframe: [P(diamond(12, 12, 10.5, 2), 'b', { tint: 'slate' }), P(diamond(12, 12, 4.5, 1), 'n', { tint: 'amber' })],
  'keyframe-insert': [P(diamond(9.5, 11, 8.8, 1.8), 'b', { tint: 'slate' }), L(plus(18, 18, 3.5), 'n', { tint: 'green', w: 2.6 })],
  'onion-skin': [L(ci(8.3, 12, 5), 's', { tint: 'lilac', w: 2 }), P(ci(15.25, 12, 6.5), 'n', { tint: 'violet' })],
  'mark-in': [L('M17 3.5h-6.5v17H17', 'b', { tint: 'slate', w: 2.9 }), P(rp([[3, 8, 1], [8, 12, 1], [3, 16, 1]]), 'n', { tint: 'coral', g: 0 })],
  'mark-out': [L('M7 3.5h6.5v17H7', 'b', { tint: 'slate', w: 2.9 }), P(rp([[21, 8, 1], [16, 12, 1], [21, 16, 1]]), 'n', { tint: 'coral' })],
  'ripple-edit': [L('M12.5 3.5H8v17h4.5', 'b', { tint: 'slate', w: 2.7 }), L('M12.5 12h8M17.3 8.7l3.3 3.3-3.3 3.3', 'n', { tint: 'amber', w: 2.5 })],
  'rolling-edit': [L('M12 3v18', 'b', { tint: 'slate', w: 2.9 }), P(rp([[8, 7, 1.2], [8, 17, 1.2], [1.8, 12, 1.2]]) + rp([[16, 7, 1.2], [22.2, 12, 1.2], [16, 17, 1.2]]), 'n', { tint: 'coral' })],
  slip: [L('M3.5 4v16M20.5 4v16', 'b', { tint: 'slate', w: 2.9 }), L('M7.5 12h9M10 9.2L7.2 12l2.8 2.8M14 9.2l2.8 2.8-2.8 2.8', 'n', { tint: 'amber', w: 2.2 })],
  'slide-edit': [P(rr(8, 5, 8, 14, 1.9), 'b', { tint: 'slate' }), P(rp([[5.9, 7.5, 1.1], [5.9, 16.5, 1.1], [0.8, 12, 1.1]]) + rp([[18.1, 7.5, 1.1], [23.2, 12, 1.1], [18.1, 16.5, 1.1]]), 'n', { tint: 'amber' })],
  'rate-stretch': [P(rr(2.25, 4, 11, 16, 2.4), 'b', { tint: 'slate' }), L('M16 12h5M18.3 8.9l3 3.1-3 3.1', 'n', { tint: 'amber', w: 2.4 }), H('M5.5 9.5l2.5 2.5-2.5 2.5', { w: 1.7 })],
  'track-select-forward': [P(rr(2.25, 4.5, 9.5, 6.75, 1.8), 'b', { tint: 'slate' }), P(rr(2.25, 12.75, 9.5, 6.75, 1.8), 's', { tint: 'steel' }), L('M14.5 12h6.25M17.4 8.6l3.5 3.4-3.5 3.4', 'n', { tint: 'violet', w: 2.6 })],
  'track-select-backward': [P(rr(12.25, 4.5, 9.5, 6.75, 1.8), 'b', { tint: 'slate' }), P(rr(12.25, 12.75, 9.5, 6.75, 1.8), 's', { tint: 'steel' }), L('M9.5 12H3.25M6.6 8.6L3.1 12l3.5 3.4', 'n', { tint: 'violet', w: 2.6 })],
  'insert-edit': [P(r4(2.25, 13.5, 6, 7, 1.8, 0.6, 0.6, 1.8), 'b', { tint: 'slate' }), P(r4(15.75, 13.5, 6, 7, 0.6, 1.8, 1.8, 0.6), 'b', { tint: 'slate' }), L('M12 3v14.5M8.5 14.2l3.5 3.6 3.5-3.6', 'n', { tint: 'amber', w: 2.5, g: 0 })],
  'overwrite-edit': [P(rr(2.25, 14.25, 19.5, 6.5, 1.9), 'b', { tint: 'slate' }), P(rr(7, 13, 10, 9, 1.9), 'n', { tint: 'coral' }), L('M12 2.75v7M8.8 6.9L12 10l3.2-3.1', 'n', { tint: 'coral', w: 2.3, g: 0 })],
  waveform: [L('M3 10.5v3M7.5 7v10M16.5 7v10M21 10.5v3', 'b', { tint: 'slate', w: 2.5 }), L('M12 3v18', 'n', { tint: 'teal', w: 2.7 })],
  mute: [P('M4.25 8.5h2.6l4.7-4.2c.8-.7 2-.1 2 .9v13.6c0 1-1.2 1.6-2 .9l-4.7-4.2h-2.6a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2z', 'b', { tint: 'slate' }), L('M17 9.5l4.5 5M21.5 9.5l-4.5 5', 'n', { tint: 'red', w: 2.3 })],
  nest: [P(rr(2.25, 3, 19.5, 6, 1.8), 'n', { tint: 'violet' }), P(rr(2.25, 10.5, 9, 4.5, 1.4), 'b', { tint: 'slate' }), P(rr(12.75, 10.5, 9, 4.5, 1.4), 'b', { tint: 'slate' }), P(rr(6, 16.5, 12, 4.5, 1.4), 's', { tint: 'steel' })],
  drive: [P('M6.7 4h10.6c1 0 1.9.6 2.3 1.5l2 5.5H2.4l2-5.5C4.8 4.6 5.7 4 6.7 4z', 'b', { tint: 'steel' }), P(r4(2.25, 12.5, 19.5, 7.5, 0.8, 0.8, 2.8, 2.8), 'b', { tint: 'slate' }), P(ci(17.5, 16.25, 1.4), 'n', { tint: 'green' })],

  // More ways to paint, distort and repeat.
  'blob-brush': [P('M2.25 16.5c0-3 2.5-4.5 5-4.3 2.7.2 3.3 2.3 5.7 2.3 2 0 2.7-1.3 4.3-1.3a4.25 4.25 0 0 1 0 8.5H6.5a4.7 4.7 0 0 1-4.25-5.2z', 'n', { tint: 'coral' }), P(r4(15, 1.5, 5, 9, 1.7, 1.7, 0.8, 0.8), 'b', { turn: 28, tint: 'slate' })],
  crystallize: [P(rp([[12, 1.5, 0.8], [14.4, 7.85, 0.5], [21.1, 6.75, 0.8], [16.8, 12, 0.5], [21.1, 17.25, 0.8], [14.4, 16.15, 0.5], [12, 22.5, 0.8], [9.6, 16.15, 0.5], [2.9, 17.25, 0.8], [7.2, 12, 0.5], [2.9, 6.75, 0.8], [9.6, 7.85, 0.5]]), 'b', { tint: 'slate' }), P(ci(12, 12, 2.5), 'n', { tint: 'violet' })],
  scallop: [P('M2.25 13.5a3.25 3.25 0 0 1 6.5 0 3.25 3.25 0 0 1 6.5 0 3.25 3.25 0 0 1 6.5 0v4.75a2.5 2.5 0 0 1-2.5 2.5H4.75a2.5 2.5 0 0 1-2.5-2.5z', 'b', { tint: 'slate' }), P(ci(12, 5.25, 3), 'n', { tint: 'violet' })],
  wrinkle: [L('M3 7.5l3-3 3 3 3-3 3 3 3-3 3 3', 'b', { tint: 'slate', w: 2.5 }), L('M3 13.75l3-3 3 3 3-3 3 3 3-3 3 3', 'n', { tint: 'violet', w: 2.5 }), L('M3 20l3-3 3 3 3-3 3 3 3-3 3 3', 'b', { tint: 'slate', w: 2.5 })],
  'symbol-sprayer': [P(rr(8.25, 9, 11, 12.75, 2.8), 'b', { tint: 'slate' }), P(r4(10.75, 3.5, 6, 4, 1.5, 1.5, 0.4, 0.4), 's', { tint: 'steel' }), P(ci(6, 3.9, 1.7) + ci(2.9, 7.4, 1.7) + ci(6, 8.9, 1.4), 'n', { tint: 'coral' })],
  flare: [L('M12 2.75v4M12 17.25v4M2.75 12h4M17.25 12h4', 'b', { tint: 'slate', w: 2.5 }), L('M6 6l1.8 1.8M18 6l-1.8 1.8M6 18l1.8-1.8M18 18l-1.8-1.8', 's', { tint: 'steel', w: 2 }), P(ci(12, 12, 3.2), 'n', { tint: 'amber' })],
  'polar-grid': [L(ci(12, 12, 8.6), 'b', { tint: 'slate', w: 2.3 }), H('M12 0v24M0 12h24', { w: 1.7 }), L(ci(12, 12, 4.6), 's', { tint: 'steel', w: 2 }), P(ci(12, 12, 1.9), 'n', { tint: 'violet' })],
  'gradient-freeform': [P('M12.5 2.25c4.8 0 9.25 3.4 9.25 8.5 0 3.5-2.1 4.9-2.6 7.2-.6 2.6-2.9 3.8-6.4 3.8-6 0-10.5-3.5-10.5-9.5 0-5.7 4.7-10 10.25-10z', 'b', { tint: 'slate' }), P(ci(8.5, 9, 2.7), 's', { tint: 'lilac' }), P(ci(15.2, 14.3, 3.3), 'n', { tint: 'violet' })],
  'color-guide': [P(ci(12, 7.25, 5), 'b', { tint: 'coral' }), P(ci(7.25, 15.75, 5), 'b', { tint: 'amber' }), P(ci(16.75, 15.75, 5), 'n', { tint: 'violet' })],
  'cut-line': [P(rr(3.25, 2.25, 17.5, 7.75, 2.2), 'b', { tint: 'slate' }), P(rr(3.25, 14, 17.5, 7.75, 2.2), 's', { tint: 'steel' }), L('M1.7 12h20.6', 'n', { tint: 'red', w: 1.7, g: 0.5 })],
  'web-slice': [P(r4(2.25, 3, 19.5, 5.25, 3, 3, 0.7, 0.7), 'b', { tint: 'slate' }), P(r4(2.25, 9.75, 8, 11.25, 0.7, 0.7, 0.7, 3), 'b', { tint: 'slate' }), P(r4(11.75, 9.75, 10, 11.25, 0.7, 0.7, 3, 0.7), 'n', { tint: 'violet' })],
  marquee: [L(rr(3.5, 5, 17, 14, 2.5), 'b', { tint: 'slate', w: 2.5, dash: [2.3, 3.7] }), P(ci(12, 12, 2.7), 'n', { tint: 'violet' })],
  'rotate-view': [L('M4.2 8.5A8.7 8.7 0 1 1 3.3 12.5', 'b', { tint: 'slate', w: 2.7 }), P(rp([[1.2, 4, 1], [8.7, 6.2, 1], [3.3, 11.3, 1]]), 'b', { tint: 'slate', g: 0 }), P(rr(8.75, 8.75, 6.5, 6.5, 1.5), 'n', { tint: 'violet', turn: 20 })],
  'type-vertical-area': [L(rr(3.25, 3.25, 17.5, 17.5, 3), 'b', { tint: 'slate', w: 2.2 }), L('M8 8.25h8M12 8.25v8', 'n', { tint: 'violet', w: 2.3 })],
  'type-vertical-path': [L('M3.25 7V4.5H13V7M8.125 4.5v14.75M5.75 19.25h4.75', 'b', { tint: 'slate', w: 2.4 }), L('M17.5 3.5c3.5 5-1.5 11 1.5 17', 'n', { tint: 'violet', w: 2.3 })],

  // Shapes and what is done with them.
  'shape-rectangle': [P(rr(2.25, 4.5, 19.5, 15, 1.5), 'b', { tint: 'slate' }), P(ci(12, 12, 2.7), 'n', { tint: 'coral' })],
  'shape-rounded-rectangle': [P(rr(2.25, 4.5, 19.5, 15, 6), 'b', { tint: 'slate' }), P(ci(12, 12, 2.7), 'n', { tint: 'coral' })],
  'shape-ellipse': [P(ci(12, 12, 9.75), 'b', { tint: 'slate' }), P(ci(12, 12, 3), 'n', { tint: 'coral' })],
  artboards: [P(rr(2.25, 2.25, 11, 14, 2), 'b', { tint: 'slate' }), P(rr(14.75, 8.25, 7, 13.5, 1.8), 'n', { tint: 'violet' }), P(rr(6.25, 17.75, 7, 4, 1.3), 's', { tint: 'steel' })],
  pathfinder: [P(SQUARE, 'b', { tint: 'slate' }), P(ci(15.5, 15.5, 6.25), 'n', { tint: 'violet' })],
  'pathfinder-merge': [P(SQUARE, 'n', { tint: 'violet', g: 1 }), P(OTHER, 'n', { tint: 'violet', g: 1 }), P(CROSS, 's', { tint: 'lilac' })],
  'pathfinder-crop': [L(rr(3.25, 3.25, 11, 11, 2), 's', { tint: 'steel', w: 2 }), P(rr(8.75, 8.75, 13, 13, 2.6), 'b', { tint: 'slate' }), P(CROSS, 'n', { tint: 'violet' })],
  'pathfinder-outline': [L(rr(3.25, 3.25, 11, 11, 2), 'b', { tint: 'slate', w: 2.2 }), H(rr(9.75, 9.75, 11, 11, 2), { solid: true }), L(rr(9.75, 9.75, 11, 11, 2), 'n', { tint: 'violet', w: 2.2 })],
  subtract: [P(SQUARE, 'n', { tint: 'violet' }), H(rr(8.75, 8.75, 13, 13, 2.6), { solid: true, node: true }), L(rr(11.2, 11.2, 9.5, 9.5, 1.8), 's', { tint: 'steel', w: 1.9, dash: [1.7, 3], flush: true })],
  intersect: [L(rr(3.25, 3.25, 11, 11, 2), 'b', { tint: 'slate', w: 2.2 }), L(rr(9.75, 9.75, 11, 11, 2), 'b', { tint: 'slate', w: 2.2 }), P(CROSS, 'n', { tint: 'violet' })],
  'draw-normal': [P(rr(2.25, 2.25, 12.5, 12.5, 2.6), 'b', { tint: 'slate' }), P(ci(16, 16, 5.75), 'n', { tint: 'violet' })],
  'draw-behind': [P(ci(16, 16, 5.75), 'n', { tint: 'violet' }), P(rr(2.25, 2.25, 12.5, 12.5, 2.6), 'b', { tint: 'slate' })],
  'draw-inside': [L(rr(3.25, 3.25, 17.5, 17.5, 3.5), 'b', { tint: 'slate', w: 2.3 }), P(ci(12, 12, 4.7), 'n', { tint: 'violet' })],
  trim: [L('M3.5 19.5L20.5 4.5', 'b', { tint: 'slate' }), H(rr(7.5, 7.5, 9, 9, 1), { solid: true }), L('M9.25 9.25l5.5 5.5', 'n', { tint: 'red', w: 2.7, flush: true })],
  extend: [L('M20 3.5v17', 'b', { tint: 'slate', w: 2.9 }), L('M3.25 12h4', 'b', { tint: 'slate', w: 2.9 }), L('M10.75 12h5M13.3 8.7l3.2 3.3-3.2 3.3', 'n', { tint: 'violet', w: 2.5 })],
  reverse: [L('M20 7.5H7M10.5 3.5L6.3 7.5l4.2 4', 'b', { tint: 'slate', w: 2.7 }), L('M4 16.5h13M13.5 12.5l4.2 4-4.2 4', 'n', { tint: 'violet', w: 2.7 })],
  snap: [L('M3.5 3.5v17M3.5 12h5', 'b', { tint: 'slate', w: 2.5, dash: [2.3, 3.5] }), P(rr(8, 5.5, 13.5, 13, 2.8), 'n', { tint: 'violet' })],
  plane: [P(rp([[7.75, 4.5, 1.8], [22.5, 4.5, 1.8], [16.25, 19.5, 1.8], [1.5, 19.5, 1.8]]), 'b', { tint: 'slate' }), P(ci(12, 12, 2.7), 'n', { tint: 'coral' })],
  heart: [P('M10.9 20.9C5.6 17 2.25 13.5 2.25 9.2a5.25 5.25 0 0 1 9.75-2.7 5.25 5.25 0 0 1 9.75 2.7c0 4.3-3.35 7.8-8.65 11.7-.7.5-1.5.5-2.2 0z', 'n', { tint: 'red' })],

  // Video and animation: the source, the target and the cut between them.
  insert: [P(rr(2.25, 4.5, 7, 15, 2), 'b', { tint: 'slate' }), P(rr(14.75, 4.5, 7, 15, 2), 'b', { tint: 'slate' }), P(rr(10.5, 2.25, 3, 19.5, 1.2), 'n', { tint: 'amber' })],
  lift: [P(r4(2.25, 14, 6, 6.5, 1.8, 0.6, 0.6, 1.8), 'b', { tint: 'slate' }), P(r4(15.75, 14, 6, 6.5, 0.6, 1.8, 1.8, 0.6), 'b', { tint: 'slate' }), P(rr(8.5, 4, 7, 6.5, 1.7), 'n', { tint: 'amber' })],
  extract: [P(r4(2.75, 14, 8.5, 6.5, 1.8, 0.6, 0.6, 1.8), 'b', { tint: 'slate' }), P(r4(12.75, 14, 8.5, 6.5, 0.6, 1.8, 1.8, 0.6), 'b', { tint: 'slate' }), P(rr(8.5, 4, 7, 6.5, 1.7), 'n', { tint: 'amber' })],
  proxy: [P(rr(2.25, 4, 19.5, 13, 2.8), 'b', { tint: 'slate' }), P(rr(11.5, 11.5, 10.25, 8.5, 2.2), 'n', { tint: 'violet' })],
  remix: [L('M3.5 7h3.3c1.7 0 2.9.8 3.9 2.2l2.6 5.6c1 1.4 2.2 2.2 3.9 2.2h2.5', 'b', { tint: 'slate', w: 2.7 }), L('M3.5 17h3c1.5 0 2.7-.6 3.6-1.7M13.9 8.7c.9-1.1 2-1.7 3.5-1.7h2.5', 'n', { tint: 'teal', w: 2.7 })],
  'sync-lock': [L('M4 11.5a7 7 0 0 1 12.7-3.7M17.3 3.25v5h-5', 'b', { tint: 'slate', w: 2.5 }), L('M13.9 14.5v-.7a2.1 2.1 0 0 1 4.2 0v.7', 'n', { tint: 'amber', w: 1.9, g: 0 }), P(rr(11.5, 14.5, 9, 7, 2), 'n', { tint: 'amber', g: 0 }), L('M4 15.5a7 7 0 0 0 3.5 3.7', 'b', { tint: 'slate', w: 2.5 })],
  'frame-insert': [P(rr(2.25, 5, 6, 14, 1.7), 'b', { tint: 'slate' }), P(rr(9.75, 5, 6, 14, 1.7), 'b', { tint: 'slate' }), L(plus(18.5, 17.5, 3.2), 'n', { tint: 'green', w: 2.5 })],
  'keyframe-blank-insert': [L(diamond(9.5, 11, 7, 1.4), 'b', { tint: 'slate', w: 2.3 }), L(plus(18, 18, 3.5), 'n', { tint: 'green', w: 2.6 })],
  'freeform-view': [P(rr(2.25, 3.25, 10, 8, 2), 'b', { tint: 'slate' }), P(rr(13.75, 6.25, 8, 6.5, 1.7), 'n', { tint: 'violet' }), P(rr(5.75, 14.25, 11, 6.75, 1.9), 's', { tint: 'steel' })],
  offline: [P(rr(2.25, 4.5, 19.5, 15, 3), 'b', { tint: 'slate' }), L('M9 9l6 6M15 9l-6 6', 'n', { tint: 'red', w: 2.5 })],
  'mountain-small': [P(rp([[12, 6.5, 1.8], [21.75, 19, 1.6], [2.25, 19, 1.6]]), 'b', { tint: 'slate' }), P(ci(18.5, 6.5, 2.5), 'n', { tint: 'amber' })],

  // Retouching and selecting, for a photograph.
  burn: [P('M12.7 1.9c.3-.5.9-.5 1.2 0 3.3 4.2 6.1 7.6 6.1 12a8 8 0 0 1-16 0c0-2.9 1.3-4.9 3-6.6.5-.5 1.2-.3 1.4.3l.7 2c2.3-1.9 3.5-4.2 3.6-7.7z', 'b', { tint: 'coral' }), P('M12 12.7c2 1.7 3.2 3.1 3.2 4.7a3.2 3.2 0 0 1-6.4 0c0-1.6 1.2-3 3.2-4.7z', 'n', { tint: 'amber' })],
  smudge: [L('M3.25 18.5c3.5 2.5 6-1.5 9-1s4.5 3 8.5 1', 'n', { tint: 'violet', w: 2.9 }), P(r4(8.5, 2, 6, 12.25, 3, 3, 3, 3), 'b', { turn: 30, tint: 'peach' })],
  heal: [P(rr(1.5, 7.5, 21, 9, 4.5), 'b', { turn: -45, tint: 'peach' }), P(rr(8.7, 8.7, 6.6, 6.6, 1.7), 'n', { turn: -45, tint: 'coral' })],
  'history-brush': [L('M4 10.5a7 7 0 1 1 1.4 6.2M3.5 4.5v6h6', 'b', { tint: 'slate', w: 2.5 }), P('M11.5 22.3c-1.3-.2-1.7-1.2-1.1-2.2.5-.8.4-1.5.6-2.4.4-1.7 1.9-2.9 3.5-2.5 1.7.4 2.5 2 2.2 3.6-.5 2.3-2.7 3.9-5.2 3.5zM17.3 14.4l4.5-7.8c.3-.5.8-.5 1.1-.2.3.3.4.7.1 1.2l-4.2 8c-.6-.5-1-.9-1.5-1.2z', 'n', { tint: 'coral', g: 0 })],
  'eraser-background': [P(rr(2.25, 2.25, 5.7, 5.7, 1) + rr(8.7, 8.7, 5.7, 5.7, 1), 's', { tint: 'steel' }), P(rr(8.7, 2.25, 5.7, 5.7, 1) + rr(2.25, 8.7, 5.7, 5.7, 1), 's', { tint: 'steel' }), P(r4(11.75, 8.75, 8, 12.5, 2, 2, 2, 2), 'b', { turn: 45, tint: 'slate' }), P(r4(11.75, 8.75, 8, 5, 2, 2, 0.5, 0.5), 'n', { turn: 45, tint: 'rose' })],
  'eraser-magic': [P(r4(6, 6.5, 9, 9, 0.6, 0.6, 2.3, 2.3), 'b', { turn: 45, tint: 'slate' }), P(r4(6, 0.4, 9, 4.6, 2.3, 2.3, 0.6, 0.6), 'b', { turn: 45, tint: 'rose' }), P('M5 1.5c.4 2.3 1.2 3.1 3.5 3.5C6.2 5.4 5.4 6.2 5 8.5 4.6 6.2 3.8 5.4 1.5 5 3.8 4.6 4.6 3.8 5 1.5zM18.5 15.5c.3 1.9 1 2.6 2.9 2.9-1.9.3-2.6 1-2.9 2.9-.3-1.9-1-2.6-2.9-2.9 1.9-.3 2.6-1 2.9-2.9z', 'n', { tint: 'amber' })],
  'color-sampler': [P('M12 2.25a9.75 9.75 0 1 1 0 19.5 9.75 9.75 0 0 1 0-19.5z', 'b', { tint: 'slate' }), H('M12 0v7M12 17v7M0 12h7M17 12h7', { w: 1.7 }), P(ci(12, 12, 3.3), 'n', { tint: 'teal' })],
  'marquee-ellipse': [L(ci(12, 12, 8.7), 'b', { tint: 'slate', w: 2.5, dash: [2.2, 3.6] }), P(ci(12, 12, 2.7), 'n', { tint: 'violet' })],
  'marquee-row': [L('M3.25 5.5h17.5M3.25 18.5h17.5', 'b', { tint: 'slate', w: 2.5, dash: [2.3, 3.7] }), P(rr(2.25, 9.75, 19.5, 4.5, 1.5), 'n', { tint: 'violet' })],
  'marquee-column': [L('M5.5 3.25v17.5M18.5 3.25v17.5', 'b', { tint: 'slate', w: 2.5, dash: [2.3, 3.7] }), P(rr(9.75, 2.25, 4.5, 19.5, 1.5), 'n', { tint: 'violet' })],
  'perspective-crop': [L(rp([[7, 4.5, 1.2], [17, 4.5, 1.2], [20.5, 19.5, 1.2], [3.5, 19.5, 1.2]]), 'b', { tint: 'slate', w: 2.5 }), L('M5.9 12h12.2M12 5.5v13', 'n', { tint: 'violet', w: 1.7, g: 1, flush: true })],
  'quick-selection': [L(ci(9.5, 14.5, 6), 'b', { tint: 'slate', w: 2.4, dash: [2, 3.4] }), P('M12.3 14.6c-.9-.2-1.2-1-.7-1.8.5-.7.5-1.3.7-2 .5-1.5 1.9-2.3 3.3-1.8 1.4.5 2 1.9 1.5 3.3-.7 1.8-2.7 2.7-4.8 2.3zM17.6 8.2l3.3-5.7c.3-.5.8-.5 1.1-.2.3.2.4.6.2 1.1l-3 6c-.5-.5-1-.9-1.6-1.2z', 'n', { tint: 'violet', g: 0 })],
  'type-mask': [L('M7 9V6.5h10V9M12 6.5v11M9.5 17.5h5', 'n', { tint: 'violet', w: 2.5 }), L('M3 6V3h3M18 3h3v3M21 18v3h-3M6 21H3v-3', 'b', { tint: 'slate', w: 2.2 })],
  speed: [L('M4.7 18.5a9.2 9.2 0 1 1 14.6 0', 'b', { tint: 'slate', w: 2.9 }), P('M16.6 7.3c.5-.5 1.2 0 .9.7l-3.1 6.9a2.65 2.65 0 1 1-4.3-2.4z', 'n', { tint: 'coral' })],
  diamond: [P(rp([[12, 1.5, 1.7], [20.5, 12, 1.7], [12, 22.5, 1.7], [3.5, 12, 1.7]]), 'b', { tint: 'slate' }), P(ci(12, 12, 2.7), 'n', { tint: 'coral' })],

  // Light and film.
  dodge: [P(ci(9.5, 9.5, 7.25), 'b', { tint: 'slate' }), L('M15.5 15.5l4.75 4.75', 'n', { tint: 'amber', w: 3.5 })],
  'lasso-magnetic': [L('M8 16.5C4.7 15.7 2.9 13.5 3.3 10.7 3.8 7 8 4 13 4c4.5 0 7.7 2 7.7 5', 'b', { tint: 'slate', w: 2.5 }), P('M11 14.25V12.5h3.2v2a2.3 2.3 0 0 0 4.6 0v-2H22v1.75a5.5 5.5 0 0 1-11 0z', 'n', { tint: 'coral' })],
  clapper: [P(r4(2.25, 10.5, 19.5, 10.75, 0.8, 0.8, 2.8, 2.8), 'b', { tint: 'slate' }), P('M3.5 4.9l15.3-2.75c.9-.15 1.7.4 1.85 1.3l.5 2.9c.1.5-.2.9-.7 1L3.7 9c-.7.1-1.3-.3-1.4-1l-.4-1.6c-.1-.7.6-1.4 1.6-1.5z', 'n', { tint: 'amber' }), H('M7.5 2.5l2.7 6.5M13.2 1.5l2.7 6.5', { w: 1.7, node: true })],

  // One drawing per photo tool, so no two tools share one.
  'select-direct': [L(rp([[4.1, 3.9, 1], [17.6, 9.4, 1], [11.6, 11.6, 0.6], [9.4, 17.6, 1]]), 'b', { tint: 'slate', w: 2.2 }), P(rr(15.75, 15.75, 5.75, 5.75, 1.4), 'n', { tint: 'violet' })],
  'slice-select': [P(rr(2.25, 2.25, 19.5, 19.5, 3), 'b', { tint: 'slate' }), H('M1 9.5h22M9.5 1v22', { w: 1.5 }), P(rp([[8.5, 8.5, 1.3], [22.5, 14, 1.3], [16.2, 16.2, 1.2], [14, 22.5, 1.3]]), 'n', { tint: 'violet' })],
  'lasso-polygon': [L('M8 17.5L3.6 9.3 11.2 3.6l9.2 4.6-3 7.3', 'b', { tint: 'slate', w: 2.5 }), P(ci(12.6, 18.2, 3.3), 'n', { tint: 'coral' })],
  'pen-freeform': [...NIB, L('M13 19.5c1.4-3 2.8-3 4.2-.4s2.7 2 4.3-1.4', 'n', { tint: 'violet', w: 2.4 })],
  'convert-point': [L('M3.5 20L12 7l8.5 13', 'b', { tint: 'slate', w: 2.7 }), P(rp([[12, 1.4, 1.2], [17, 6.4, 1.2], [12, 11.4, 1.2], [7, 6.4, 1.2]]), 'n', { tint: 'coral' })],
  'type-mask-vertical': [L('M8 8.25V6h8v2.25M12 6v6', 'n', { tint: 'violet', w: 2.4 }), L('M12 12v5.5M9.3 15.2L12 17.9l2.7-2.7', 'n', { tint: 'violet', w: 2 , g: 1 }), L('M3 6V3h3M18 3h3v3M21 18v3h-3M6 21H3v-3', 'b', { tint: 'slate', w: 2.2 })],
  'heal-spot': [L(ci(12, 12, 8.7), 'b', { tint: 'slate', w: 2.3, dash: [2.2, 3.6] }), P(rr(5.7, 9.2, 12.6, 5.6, 2.8), 'n', { turn: -45, tint: 'coral' })],
  'heal-magic': [P(rr(2.2, 9.7, 20, 8.4, 4.2), 'b', { turn: -45, tint: 'peach' }), P(rr(9, 10.7, 6.4, 6.4, 1.7), 's', { turn: -45, tint: 'coral' }), P('M5.25 1.25c.45 2.7 1.3 3.55 4 4-2.7.45-3.55 1.3-4 4-.45-2.7-1.3-3.55-4-4 2.7-.45 3.55-1.3 4-4z', 'n', { tint: 'amber' })],
  patch: [L('M9.5 17.3C5.5 16.8 3.2 14.2 3.5 10.9 3.9 6.7 7.7 3.8 12.5 3.8c4.3 0 7.4 1.9 8.1 5', 'b', { tint: 'slate', w: 2.5 }), P(rr(11.5, 11.5, 10.25, 10.25, 2.6), 'n', { tint: 'coral' }), H('M14.7 16.625h3.85M16.625 14.7v3.85', { w: 1.5, node: true })],
  'content-move': [L(rr(3.4, 3.4, 11, 11, 2.4), 'b', { tint: 'slate', w: 2.3, dash: [2.3, 3.3] }), P(rr(10.25, 10.25, 11.5, 11.5, 2.8), 'n', { tint: 'violet' }), H('M13.3 16h5M16.2 13.5l2.5 2.5-2.5 2.5', { w: 1.5, node: true })],
  'brush-color': [P('M10.3-.6c.1-2.3 3.3-2.3 3.4 0l1.1 11.9H9.2z', 'b', { ...TILT, tint: 'slate' }), P('M9 12.8h6c1.7 2.9 1.6 6.1-.3 8.3-1.2 1.4-2.9 2.3-5.3 2.7.7-1.2.8-2.3.2-3.7C8.5 17.6 7.8 15.3 9 12.8z', 'b', { ...TILT, tint: 'slate' }), P(ci(17.75, 17.75, 4), 'n', { tint: 'coral' })],
  count: [P(ci(6.75, 6.75, 4.5), 'b', { tint: 'slate' }), P(ci(17.25, 6.75, 4.5), 'b', { tint: 'slate' }), P(ci(6.75, 17.25, 4.5), 'b', { tint: 'slate' }), P(ci(17.25, 17.25, 4.5), 'n', { tint: 'coral' })],
  sharpen: [P(rp([[11.25, 3.2, 1], [11.25, 21, 1], [1.8, 21, 1.5]]), 'b', { tint: 'slate' }), P(rp([[12.75, 3.2, 1], [22.2, 21, 1.5], [12.75, 21, 1]]), 'n', { tint: 'violet' })],
  sponge: [P('M5.75 8.5c1.4 0 1.6.9 3 .9s1.9-.9 3.5-.9 2 .9 3.3.9c3 0 4.7 2.2 4.7 5.2 0 4.5-2.7 7.15-7.5 7.15H8.5c-4 0-6.25-2.6-6.25-6.7 0-3.9 1.1-6.55 3.5-6.55z', 'b', { tint: 'amber' }), H('M6.8 13.3h.01M11.6 14.6h.01M8.5 17.9h.01M15.6 13.5h.01M14.3 18.2h.01', { w: 2.2 }), P(ci(18.9, 4.9, 2.7) + ci(12.9, 3.9, 1.7), 'n', { tint: 'sky' })],
  'stamp-pattern': [P('M12 2a4 4 0 0 0-3.75 5.4c.75 2 1 3.2.75 5.35h6c-.25-2.15 0-3.35.75-5.35A4 4 0 0 0 12 2z', 'b', { tint: 'slate' }), P(r4(3.5, 14.25, 17, 4, 2, 2, 0.6, 0.6), 'b', { tint: 'slate' }), P(rr(3.5, 19.75, 4.25, 2.25, 0.7) + rr(9.875, 19.75, 4.25, 2.25, 0.7) + rr(16.25, 19.75, 4.25, 2.25, 0.7), 'n', { tint: 'coral' })],
  'shape-star': [P(rp([0, 1, 2, 3, 4].flatMap((i) => [[10.75, 1.4], [5.4, 0.6]].map(([r, round], k) => { const a = ((i * 2 + k) * Math.PI) / 5 - Math.PI / 2; return [12 + r * Math.cos(a), 12.7 + r * Math.sin(a), round]; }))), 'b', { tint: 'slate' }), P(ci(18.75, 18.5, 3), 'n', { tint: 'coral' })],
  'shape-custom': [P(ci(12, 6.9, 4.65) + ci(6.9, 12, 4.65) + ci(17.1, 12, 4.65) + ci(12, 17.1, 4.65) + rr(7.5, 7.5, 9, 9, 1), 'b', { tint: 'slate' }), P(ci(12, 12, 2.7), 'n', { tint: 'coral' })],

  // And one per vector tool.
  'cut-mirror': [P('M9.5 3.6v16.8a.9.9 0 0 1-.9.9A6.9 9.3 0 0 1 8.6 2.7a.9.9 0 0 1 .9.9z', 'b', { tint: 'slate' }), P('M14.5 3.6v16.8c0 .5.4.9.9.9a6.9 9.3 0 0 0 0-18.6.9.9 0 0 0-.9.9z', 's', { tint: 'steel' }), L('M12 1.7v20.6', 'n', { tint: 'red', w: 1.7, dash: [3.1, 2.7], g: 0.5 })],
  'cut-rect': [P(rr(2.25, 2.25, 15, 15, 2.8), 'b', { tint: 'slate' }), L(rr(9.5, 9.5, 11.5, 11.5, 2), 'n', { tint: 'red', w: 1.9, dash: [3.2, 2.5] })],
  contour: [L(rp([[12, 1, 3.2], [23.2, 20.8, 3.2], [0.8, 20.8, 3.2]]), 'n', { tint: 'violet', w: 2 }), P(rp([[12, 8, 1.3], [17.4, 17.4, 1.3], [6.6, 17.4, 1.3]]), 'b', { tint: 'slate' })],
  'arrowhead-extend': [L('M2.6 12h6', 'b', { tint: 'slate', w: 2.9 }), P(anchor(10.2, 12), 'b', { tint: 'slate' }), L('M14.6 12h6M17.2 8.3l3.7 3.7-3.7 3.7', 'n', { tint: 'violet', w: 2.5 })],
  'brush-remove': [P('M10.3-.6c.1-2.3 3.3-2.3 3.4 0l1.1 11.9H9.2z', 'b', { ...TILT, tint: 'slate' }), P('M9 12.8h6c1.7 2.9 1.6 6.1-.3 8.3-1.2 1.4-2.9 2.3-5.3 2.7.7-1.2.8-2.3.2-3.7C8.5 17.6 7.8 15.3 9 12.8z', 'b', { ...TILT, tint: 'slate' }), L('M14.6 18.75h6.6', 'n', { tint: 'red', w: 2.7 })],
  'pen-smart': [...NIB, P('M18.25 13.5c.5 3 1.5 4 4.5 4.5-3 .5-4 1.5-4.5 4.5-.5-3-1.5-4-4.5-4.5 3-.5 4-1.5 4.5-4.5z', 'n', { tint: 'amber' })],
};
