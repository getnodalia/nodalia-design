// The drafting icons of a parametric sketch (Torno's Sketch tab): the tools and constraints a
// drawing editor has no use for. Same language as icons.mjs, which has the ones both share.
import { circle, line, poly, rect, regular } from './kit.mjs';

/** The sheet a sketch is drawn on, with a profile on it. */
const profile = (k, role = 'old') => {
  k.guide(line(4, 27.5, 28.5, 27.5));
  k.guide(line(4, 27.5, 4, 3.5));
  k.plate('M8 23.5L8 9L17 9A7.25 7.25 0 0 1 17 23.5Z', role);
};
const tick = (k, x, y) => {
  const d = line(x - 5, y, x - 1.4, y + 3.8, x + 5.2, y - 4.6);
  k.pen(d, 'halo', 5.6);
  k.pen(d, 'snap', 2.8);
};
/** A dashed construction line in the made colour, the length of the tile. */
const dashed = (k, d, width = 2.1) => k.parts.push({ d, stroke: 'made', width: k.small ? width * 1.25 : width, dash: k.small ? [4.6, 2.6] : [4, 2.4] });
const slotPath = 'M10 8.5L22 8.5A7.5 7.5 0 0 1 22 23.5L10 23.5A7.5 7.5 0 0 1 10 8.5Z';
const bend = 'M4.6 23.6A14.6 14.6 0 0 1 27.4 23.6A3.3 3.3 0 0 1 22.2 27.6A8 8 0 0 0 9.8 27.6A3.3 3.3 0 0 1 4.6 23.6Z';
const page = (k) => {
  k.plate('M5 3.5L18 3.5L24.5 10L24.5 28.5L5 28.5Z');
  k.thin(line(18, 3.5, 18, 10, 24.5, 10));
};
const corner = (k) => { k.ghost(line(6, 14, 6, 26, 18, 26)); k.old(line(6, 4, 6, 13)); k.old(line(19, 26, 28, 26)); };

/** name: [group, drawing]. */
export const SKETCH = {
  sketch: ['sketch', (k) => { profile(k, 'made'); k.pick(8, 23.5); k.pick(8, 9); }],
  'sketch-finish': ['sketch', (k) => { profile(k, 'made'); tick(k, 24, 23); }],
  'sketch-return': ['sketch', (k) => { profile(k); k.pen(line(15, 24.4, 27, 24.4), 'halo', 6); k.arrow(16, 24.4, 30, 24.4); }],
  'sketch-report': ['sketch', (k) => { profile(k); k.clear(circle(20.5, 18.5, 6.6), 2.4); k.made(line(25, 23, 29.4, 27.6)); k.plate(circle(20.5, 18.5, 6), 'made'); }],
  'sketch-constrained': ['constraint', (k) => { k.old(rect(5, 7, 18, 18)); for (const [x, y] of [[5, 7], [23, 7], [5, 25]]) k.solid(rect(x - 1.8, y - 1.8, 3.6, 3.6)); tick(k, 23, 23.5); }],
  // Lines
  'line-midpoint': ['draw', (k) => { k.made(line(4.5, 24.5, 27.5, 7.5)); k.snap(16, 16); k.pick(4.5, 24.5); k.pick(27.5, 7.5); }],
  centerline: ['draw', (k) => { for (const d of [line(3, 27, 11.5, 19.4), line(14.8, 17.1, 17.2, 14.9), line(20.5, 12.6, 29, 5)]) k.made(d); k.pick(3.6, 26.6); k.pick(28.4, 5.4); }],
  construction: ['draw', (k) => { k.old(line(4, 9, 28, 9)); dashed(k, line(4, 23, 28, 23), 2.4); k.arrow(16, 11.4, 16, 21); }],
  'construction-line': ['draw', (k) => { dashed(k, line(2.5, 28, 29.5, 4)); k.pick(9.6, 21.7); k.pick(22.4, 10.3); }],
  'construction-line-horizontal': ['draw', (k) => { k.ghost(line(16, 4, 16, 28)); dashed(k, line(1.5, 16, 30.5, 16)); k.pick(16, 16); }],
  'construction-line-vertical': ['draw', (k) => { k.ghost(line(4, 16, 28, 16)); dashed(k, line(16, 1.5, 16, 30.5)); k.pick(16, 16); }],
  'construction-line-angle': ['draw', (k) => { k.old(line(3, 26.5, 29, 26.5)); dashed(k, line(3, 26.5, 26, 3.5)); k.pen('M17.5 26.5A14.5 14.5 0 0 0 13.3 16.2', 'pick', 1.7); k.pick(4, 26.5); }],
  'construction-line-bisector': ['draw', (k) => { k.old(line(29, 27.5, 4, 27.5, 20, 4)); dashed(k, line(4, 27.5, 29, 14.2)); k.pick(4, 27.5); }],
  'construction-line-parallel': ['draw', (k) => { k.old(line(3, 22, 21, 3)); dashed(k, line(10.5, 29.5, 29.5, 9.5)); k.guide(line(12, 12.5, 20, 19.5)); }],
  'construction-line-perpendicular': ['draw', (k) => { k.old(line(3, 21.5, 29, 21.5)); k.pen(line(16, 15.5, 22, 15.5, 22, 21.5), 'pick', 1.5); dashed(k, line(16, 2, 16, 30)); k.snap(16, 21.5); }],
  'construction-line-tangent': ['draw', (k) => { k.plate(circle(13.5, 19.5, 9)); dashed(k, line(6, 2.5, 30, 21)); k.snap(19, 12.5); }],
  'construction-line-tangent-external': ['draw', (k) => { k.plate(circle(8.6, 20, 6)); k.plate(circle(24.4, 20, 4.6)); dashed(k, line(1.5, 13.2, 30.5, 15.9)); k.snap(9.1, 14); k.snap(24.8, 15.4); }],
  'construction-line-tangent-two': ['draw', (k) => { k.plate(circle(8.8, 20.6, 6)); k.plate(circle(23.6, 11, 5)); dashed(k, line(9.6, 3.6, 21.6, 28)); k.snap(14.2, 13.4); k.snap(19, 13); }],
  // Rectangles, polygons, slots
  'rectangle-rounded': ['draw', (k) => { k.shape(rect(4.5, 7, 23, 18, 6)); k.guide(line(10.5, 13, 6.2, 8.8)); k.pick(27.5, 25); k.pick(4.5, 7); }],
  'polygon-circumscribed': ['draw', (k) => { k.shape(poly(9, 5.2, 23, 5.2, 29.4, 16, 23, 26.8, 9, 26.8, 2.6, 16)); k.guide(circle(16, 16, 10.8)); k.snap(16, 16); k.pick(16, 26.8); }],
  'polygon-edge': ['draw', (k) => { k.shape(poly(9.8, 4.6, 22.2, 4.6, 28.4, 15.4, 22.2, 26.2, 9.8, 26.2, 3.6, 15.4)); k.pick(9.8, 26.2); k.pick(22.2, 26.2); }],
  'slot-center': ['draw', (k) => { k.shape(slotPath); k.guide(line(16, 16, 22, 16)); k.snap(16, 16); k.pick(22, 16); }],
  'slot-overall': ['draw', (k) => { k.shape(slotPath); k.guide(line(2.5, 16, 29.5, 16)); k.pick(2.8, 16); k.pick(29.2, 16); }],
  'slot-arc': ['draw', (k) => { k.shape(bend); k.guide('M7.2 25.6A11.3 11.3 0 0 1 24.8 25.6'); k.pick(7.2, 25.6); k.pick(24.8, 25.6); k.pick(16, 21.4); }],
  'slot-arc-center': ['draw', (k) => { k.shape('M4.4 17.4A13.4 13.4 0 0 1 27.6 17.4A3.3 3.3 0 0 1 22 20.9A6.9 6.9 0 0 0 10 20.9A3.3 3.3 0 0 1 4.4 17.4Z'); k.guide(line(7.2, 19.2, 16, 25.4, 24.8, 19.2)); k.pick(7.2, 19.2); k.pick(24.8, 19.2); k.snap(16, 26); }],
  // Curves
  conic: ['draw', (k) => { k.ghost(line(4, 26, 13, 5, 28, 20)); k.made('M4 26C10 11 16 10 28 20'); k.pick(4, 26); k.pick(28, 20); k.snap(13, 5); }],
  'spline-control-points': ['draw', (k) => { k.ghost(line(4, 25, 8, 6, 23, 6, 28, 25)); k.made('M4 25C8 6 23 6 28 25'); k.pick(8, 6); k.pick(23, 6); k.snap(4, 25); k.snap(28, 25); }],
  'spline-section': ['draw', (k) => { k.made('M3.5 22C8 8 13 9 16 16C19 23 24 24 28.5 9'); for (const [x, y] of k.small ? [[5, 18], [16, 16], [28, 11]] : [[5, 18], [10.6, 10.8], [16, 16], [21.4, 21.4], [27.6, 11.8]]) k.snap(x, y); }],
  'curve-equation': ['draw', (k) => { k.thin(line(4, 3.5, 4, 28)); k.thin(line(4, 16, 29, 16)); k.made('M4 16C7 4 12 4 16 16C20 28 25 28 28.5 16'); k.snap(4, 16); }],
  blend: ['draw', (k) => { k.old(line(3, 26, 10, 21.5)); k.old(line(22.5, 10, 29, 4)); k.made('M10 21.5C16 17.8 16.5 15.6 22.5 10'); k.snap(10, 21.5); k.snap(22.5, 10); }],
  points: ['draw', (k) => { for (const y of [7, 16, 25]) for (const x of [7, 16, 25]) k.solid(circle(x, y, k.small ? 2.6 : 2.2), x === y ? 'made' : 'old'); }],
  // Modify
  'chamfer-two-distances': ['modify', (k) => { corner(k); k.made(line(6, 10, 22, 26)); k.thin(line(2.2, 10, 2.2, 26)); k.thin(line(6, 30, 22, 30)); k.pick(6, 10); k.pick(22, 26); }],
  'chamfer-angle': ['modify', (k) => { corner(k); k.made(line(6, 11, 21, 26)); k.pen('M12 26A9 9 0 0 1 14.7 19.7', 'pick', 1.7); k.pick(6, 11); k.pick(21, 26); }],
  'offset-symmetric': ['modify', (k) => { k.old(line(3, 21.5, 14, 16, 29, 16)); k.made(line(3, 13.2, 12.4, 8.5, 29, 8.5)); k.made(line(3, 29.8, 15.6, 23.5, 29, 23.5)); if (!k.small) k.guide(line(22, 8.5, 22, 23.5)); }],
  'offset-two-sides': ['modify', (k) => { k.old(line(3, 19.4, 14, 13.9, 29, 13.9)); k.made(line(3, 12, 12.8, 7.1, 29, 7.1)); k.made(line(3, 30.4, 16, 24, 29, 24)); if (!k.small) { k.guide(line(22, 7.1, 22, 24)); k.pick(22, 7.1); k.pick(22, 24); } }],
  // What comes from elsewhere
  project: ['reference', (k) => { k.plate(poly(7, 5.5, 16, 2, 25, 5.5, 16, 9)); k.guide(line(7, 5.5, 7, 22)); k.guide(line(25, 5.5, 25, 22)); k.guide(line(16, 9, 16, 26)); k.shape(poly(7, 24, 16, 20.2, 25, 24, 16, 27.8)); }],
  include: ['reference', (k) => { k.plate(rect(4, 4, 24, 24, 1.5)); k.shape(rect(10, 10, 12, 12)); k.pick(10, 22); k.pick(22, 10); }],
  intersect: ['reference', (k) => { k.old(line(4, 27, 28, 5)); k.old('M4 8C12 9 21 17 27.5 27'); k.made(circle(16.2, 15.8, 5)); k.snap(16.2, 15.8); }],
  trace: ['reference', (k) => { k.plate(rect(4, 4, 24, 24, 1.5)); k.solid('M9.5 21C8 14 12 9 17 10C23 11 24.5 17 21 21C18 24 11 25 9.5 21Z', 'old-fill'); k.made('M9.5 21C8 14 12 9 17 10C23 11 24.5 17 21 21C18 24 11 25 9.5 21Z'); k.pick(9.6, 21); k.pick(17, 10); }],
  'file-dxf': ['reference', (k) => { page(k); k.made(line(9.5, 23.5, 9.5, 15, 15, 15)); k.made('M15 15A5 5 0 0 1 20 20L20 23.5L9.5 23.5'); }],
  'file-svg': ['reference', (k) => { page(k); k.ghost(line(9, 22.5, 11, 13.5, 18.5, 24.5, 20.5, 15.5)); k.made('M9 22.5C11 13.5 18.5 24.5 20.5 15.5'); k.pick(9, 22.5); k.pick(20.5, 15.5); }],
  airfoil: ['reference', (k) => { k.shape('M3.5 17.5C4.5 9.5 14 8.5 28.8 19.5C18 20.6 6.5 23.5 3.5 17.5Z'); k.guide(line(3.5, 17.5, 28.8, 19.5)); k.snap(3.8, 17.4); k.snap(28.4, 19.4); }],
  'spun-profile': ['reference', (k) => { k.guide(line(6, 2.5, 6, 29.5)); k.old('M6 5L17 5L17 11L25 14L25 23L13 27L6 27'); k.pen('M10 5L17 5L17 11L25 14L25 23L13 27L10 27', 'made', 2.6); k.pick(17, 5); k.pick(25, 23); }],
  'surface-project': ['reference', (k) => { k.plate('M3 22C9 15 22 27 29 18L29 26.5C22 35 9 23.5 3 30Z'); k.made(line(8, 5, 24, 5)); k.guide(line(8, 5, 8, 22)); k.guide(line(24, 5, 24, 24)); k.made('M8 24.4C13 24 18 28 24 26.4'); }],
  'surface-intersection': ['reference', (k) => { k.plate(poly(3, 11, 20, 4, 29, 11, 12, 18)); k.plate(poly(9, 21.5, 9, 7.5, 23, 13.5, 23, 28)); k.made(line(9, 16, 23, 13.5)); k.snap(9, 16); k.snap(23, 13.5); }],
  'surface-curve': ['reference', (k) => { k.plate('M4 9C10 3.5 21 12 28 6L28 23C21 29 10 20.5 4 26Z'); k.thin(line(11.6, 7.8, 11.6, 23.6)); k.made('M4 17.4C10 12 21 20.4 28 14.6'); k.thin(line(20.4, 8.8, 20.4, 25)); k.pick(16, 16.4); }],
  // Constraints
  'horizontal-vertical': ['constraint', (k) => { k.ghost(line(8, 24, 25.5, 7)); k.made(line(8, 24, 8, 4)); k.made(line(8, 24, 28, 24)); k.pick(8, 24); }],
  midpoint: ['constraint', (k) => { k.old(line(4, 23, 28, 23)); k.made(line(16, 23, 23, 5)); k.pen(line(9.6, 20, 9.6, 26), 'pick', 1.9); k.pen(line(22.4, 20, 22.4, 26), 'pick', 1.9); k.snap(16, 23); }],
  'polygon-constraint': ['constraint', (k) => { k.old(regular(16, 16.6, 12, 5)); k.made(line(16, 4.6, 27.4, 12.9)); k.made(line(4.6, 12.9, 16, 4.6)); k.pen(line(20, 6.2, 23.4, 11.2), 'pick', 1.9); k.pen(line(12, 6.2, 8.6, 11.2), 'pick', 1.9); }],
};
