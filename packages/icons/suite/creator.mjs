// Creator: drawing, painting, retouching and editing.
import { H, L, P, TILT, ci, r4, rp, rr } from './kit.mjs';

/** A sheet lying flat, seen from above and in front. */
const sheet = (y, half = 5) => rp([[12, y - half, 1.4], [21.75, y, 0.9], [12, y + half, 1.4], [2.25, y, 0.9]]);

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
};
