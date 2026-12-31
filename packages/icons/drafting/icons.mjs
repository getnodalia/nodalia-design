// NDL's drafting icons: one drawing per tool of a 2D CAD editor (Forja, the sketch editor of
// Vortia). Original artwork; see docs/iconography.md for the language.
import { circle, ellipse, line, poly, rect, regular } from './kit.mjs';

const cloud = (x, y, w, h, nx, ny) => {
  const [a, b] = [w / nx, h / ny];
  let [px, py] = [x, y];
  let d = `M${x} ${y}`;
  const bump = (dx, dy) => {
    const r = Math.round((Math.hypot(dx, dy) / 2) * 106) / 100;
    px += dx;
    py += dy;
    d += `A${r} ${r} 0 0 1 ${Math.round(px * 100) / 100} ${Math.round(py * 100) / 100}`;
  };
  for (let i = 0; i < nx; i++) bump(a, 0);
  for (let i = 0; i < ny; i++) bump(0, b);
  for (let i = 0; i < nx; i++) bump(-a, 0);
  for (let i = 0; i < ny; i++) bump(0, -b);
  return `${d}Z`;
};

/** A capital A standing on y1, w wide and h tall. */
const letterA = (k, x, y1, w, h, role, width) => {
  k.pen(line(x, y1, x + w / 2, y1 - h, x + w, y1), role, width);
  k.pen(line(x + w * 0.2, y1 - h * 0.35, x + w * 0.8, y1 - h * 0.35), role, width * 0.88);
};
const bolt = (k, x, y, s = 1) =>
  k.solid(poly(...[4, 0, -4, 9, 1, 9, -1, 16.5, 8.5, 6.5, 3, 6.5].map((v, i) => v * s + (i % 2 ? y : x))), 'pick');
const cross = (k, x, y, r = 3.6) => {
  for (const d of [line(x - r, y - r, x + r, y + r), line(x - r, y + r, x + r, y - r)]) k.pen(d, 'halo', 5);
  for (const d of [line(x - r, y - r, x + r, y + r), line(x - r, y + r, x + r, y - r)]) k.pen(d, 'gone', 2.6);
};
const plus = (k, x, y, r = 4) => {
  for (const d of [line(x - r, y, x + r, y), line(x, y - r, x, y + r)]) k.pen(d, 'halo', 5);
  for (const d of [line(x - r, y, x + r, y), line(x, y - r, x, y + r)]) k.pen(d, 'made', 2.6);
};
/** A brush whose bristles rest at x, y. */
const brush = (k, x, y, s = 1) => {
  const at = (...p) => poly(...p.map((v, i) => v * s + (i % 2 ? y : x)));
  k.clear(at(0, 0, 2, -9, 15, -22, 22, -15, 9, -2), 2.6);
  k.plate(at(15, -22, 22, -15, 13.5, -8.5, 8.5, -13.5));
  k.plate(at(8.5, -13.5, 13.5, -8.5, 9, -2, 0, 0, 2, -9), 'made');
};
const pencil = (k, x, y, s = 1) => {
  const at = (f, ...p) => f(...p.map((v, i) => v * s + (i % 2 ? y : x)));
  k.clear(at(poly, 0, 0, 1.5, -5.5, 12, -16, 16, -12, 5.5, -1.5), 2.8);
  k.plate(at(poly, 1.5, -5.5, 12, -16, 16, -12, 5.5, -1.5), 'made');
  k.solid(at(poly, 0, 0, 1.5, -5.5, 5.5, -1.5), 'made');
};
const padlock = (k, x, y, open = false) => {
  k.clear(rect(x - 6, y - 0.5, 12, 9.5, 1.5), 2.6);
  k.pen(open ? `M${x - 3.6} ${y}L${x - 3.6} ${y - 3.5}A3.6 3.6 0 0 1 ${x + 3.4} ${y - 4.8}` : `M${x - 3.6} ${y}L${x - 3.6} ${y - 2.5}A3.6 3.6 0 0 1 ${x + 3.6} ${y - 2.5}L${x + 3.6} ${y}`, 'halo', 4.4);
  k.old(open ? `M${x - 3.6} ${y}L${x - 3.6} ${y - 3.5}A3.6 3.6 0 0 1 ${x + 3.4} ${y - 4.8}` : `M${x - 3.6} ${y}L${x - 3.6} ${y - 2.5}A3.6 3.6 0 0 1 ${x + 3.6} ${y - 2.5}L${x + 3.6} ${y}`);
  k.solid(rect(x - 5.2, y, 10.4, 8.4, 1.2), open ? 'snap' : 'made');
  if (!k.small) k.solid(circle(x, y + 4.2, 1), 'halo');
};
/** Three sheets seen from above; `lit` is the one the tool is about. */
const sheets = (k, lit = 2, others = 'plate') => {
  [20, 14.5, 9].forEach((y, i) => {
    const d = poly(13, y - 5, 23, y, 13, y + 5, 3, y);
    if (i === lit) k.plate(d, 'made');
    else k[others](d);
  });
};
const flake = (k, x, y, r) => {
  const arms = [0, 60, 120].map((a) => (a * Math.PI) / 180);
  const arm = (t) => line(x - r * Math.sin(t), y - r * Math.cos(t), x + r * Math.sin(t), y + r * Math.cos(t));
  for (const t of arms) k.pen(arm(t), 'halo', 5);
  for (const t of arms) k.pen(arm(t), 'pick', 1.9);
  if (k.small) return;
  for (const t of [...arms, ...arms.map((a) => a + Math.PI)]) {
    const at = (a, l) => [x + Math.sin(t) * r * 0.55 + Math.sin(a) * l, y - Math.cos(t) * r * 0.55 - Math.cos(a) * l];
    k.pen(line(...at(t - 0.9, 2.4), ...at(0, 0), ...at(t + 0.9, 2.4)), 'pick', 1.3);
  }
};
const bulb = (k, x, y, on) => {
  const glass = circle(x, y, 5);
  k.clear(`${glass}${rect(x - 2.4, y + 5, 4.8, 4.5, 0.5)}`, 2.8);
  k.pen(glass, 'old', 1.7);
  k.solid(circle(x, y, 3.7), on ? 'light' : 'old-fill');
  k.old(line(x - 2, y + 7, x + 2, y + 7));
  k.old(line(x - 1.2, y + 9.4, x + 1.2, y + 9.4));
};
const leader = (k, text = 'plate') => {
  if (text) k[text](rect(17, 4, 11.5, 12, 1.2));
  k.thin(line(19.8, 8, 25.6, 8));
  k.thin(line(19.8, 12, 24, 12));
};
/** A building and a stretch of terrain, for what comes from another program and goes to it. */
const building = (k) => {
  k.plate(poly(3, 12, 14, 4, 25, 12, 25, 27, 3, 27));
  k.plate(rect(7, 16, 5, 11), 'made');
};
const terrain = (k) => {
  k.plate('M3 22C6 12 10 8 14 8C18 8 20 13 27 12L27 27L3 27Z');
  k.thin('M3 26C8 18 11 14 15 14C18.5 14 21 17.5 27 17');
};
const holes = (k, d) => (k.small ? '' : d);

/** name: [group, drawing], sorted by group for reading; the build sorts by name. */
export const DRAWINGS = {
  // Draw
  line: ['draw', (k) => { k.guide(line(5, 26, 27, 26)); k.guide(line(27, 26, 27, 8)); k.made(line(5, 26, 26, 6)); k.pick(5, 26); k.pick(26, 6); }],
  polyline: ['draw', (k) => { k.made('M4 25L11 9L18 20C20 24 27 24 28 17L28 7'); k.pick(4, 25); k.pick(11, 9); k.pick(18, 20); k.pick(28, 7); }],
  circle: ['draw', (k) => {
    if (!k.small) { k.guide(line(16, 1.5, 16, 30.5)); k.guide(line(1.5, 16, 30.5, 16)); }
    k.made(circle(16, 16, 11.5));
    k.guide(line(16, 16, 24.1, 7.9));
    if (!k.small) { k.thin(line(13, 16, 19, 16)); k.thin(line(16, 13, 16, 19)); }
    k.pick(24.1, 7.9);
    if (k.small) k.snap(16, 16);
  }],
  'circle-3-points': ['draw', (k) => { k.made(circle(16, 16, 11.5)); k.pick(16, 4.5); k.pick(6.1, 21.8); k.pick(25.9, 21.8); }],
  'circle-diameter': ['draw', (k) => { k.made(circle(16, 16, 11.5)); k.guide(line(7.9, 24.1, 24.1, 7.9)); k.snap(16, 16); k.pick(24.1, 7.9); }],
  'circle-2-points': ['draw', (k) => { k.made(circle(16, 16, 11.5)); k.guide(line(4.5, 16, 27.5, 16)); k.pick(4.5, 16); k.pick(27.5, 16); }],
  'circle-tangent-radius': ['draw', (k) => { k.old(line(4, 3, 4, 28, 29, 28)); k.made(circle(15.5, 16.5, 11.5)); k.guide(line(15.5, 16.5, 23.6, 8.4)); k.snap(4, 16.5); k.snap(15.5, 28); }],
  'circle-tangent': ['draw', (k) => { k.old(poly(16, 2, 30.5, 28, 1.5, 28)); k.made(circle(16, 19.3, 8.7)); k.snap(16, 28); k.snap(23.6, 15); k.snap(8.4, 15); }],
  rectangle: ['draw', (k) => { k.shape(rect(5, 7, 22, 17)); k.guide(line(5, 24, 27, 7)); k.pick(5, 24); k.pick(27, 7); }],
  'rectangle-center': ['draw', (k) => { k.shape(rect(4, 7, 24, 18)); k.guide(line(16, 16, 28, 7)); k.snap(16, 16); k.pick(28, 7); }],
  'rectangle-3-points': ['draw', (k) => { k.shape(poly(4, 19, 19, 5, 28, 14, 13, 28)); k.pick(4, 19); k.pick(19, 5); k.pick(28, 14); }],
  polygon: ['draw', (k) => { k.shape(regular(16, 16, 12, 6)); k.guide(line(16, 16, 16, 4)); k.snap(16, 16); k.pick(16, 4); }],
  slot: ['draw', (k) => { k.shape('M10 8.5L22 8.5A7.5 7.5 0 0 1 22 23.5L10 23.5A7.5 7.5 0 0 1 10 8.5Z'); k.guide(line(10, 16, 22, 16)); k.pick(10, 16); k.pick(22, 16); }],
  arc: ['draw', (k) => { k.guide(line(5, 22, 16, 22, 23.8, 14.2)); k.made('M5 22A11 11 0 0 1 27 22'); k.pick(5, 22); k.pick(27, 22); k.pick(16, 11); }],
  'arc-3-points': ['draw', (k) => { k.made('M4.5 23A11.5 11.5 0 0 1 27.5 23'); k.pick(4.5, 23); k.pick(16, 11.5); k.pick(27.5, 23); }],
  'arc-tangent': ['draw', (k) => { k.old(line(3, 25, 13, 25)); k.guide(line(13, 25, 28, 25)); k.made('M13 25A14 14 0 0 0 27 11'); k.snap(13, 25); k.pick(27, 11); }],
  'arc-center': ['draw', (k) => { k.guide(line(26, 25, 8, 25, 8, 7)); k.made('M26 25A18 18 0 0 0 8 7'); k.pick(8, 25); k.pick(26, 25); }],
  'arc-start-end': ['draw', (k) => { k.guide(line(4.5, 23, 27.5, 23)); k.made('M4.5 23A13 13 0 0 1 27.5 23'); k.pick(4.5, 23); k.pick(27.5, 23); }],
  'x-line': ['draw', (k) => { k.made(line(6, 26, 26, 6)); k.tip(28.5, 3.5, 1, -1); k.tip(3.5, 28.5, -1, 1); k.pick(16, 16); }],
  ray: ['draw', (k) => { k.made(line(6, 26, 25, 7)); k.tip(28, 4, 1, -1); k.pick(6, 26); }],
  ellipse: ['draw', (k) => { k.made(ellipse(16, 16, 12.5, 7.6)); k.guide(line(3.5, 16, 28.5, 16)); k.guide(line(16, 8.4, 16, 23.6)); k.pick(28.5, 16); k.pick(16, 8.4); k.snap(16, 16); }],
  donut: ['draw', (k) => { k.plate(circle(16, 16, 11.5) + circle(16, 16, 5), 'made'); k.snap(16, 16); }],
  spline: ['draw', (k) => { k.ghost(line(4, 24, 9, 6, 21, 27, 28, 8)); k.made('M4 24C9 6 21 27 28 8'); k.pick(4, 24); k.pick(9.5, 6.5); k.pick(20.5, 26); k.pick(28, 8); }],
  point: ['draw', (k) => { for (const d of [line(16, 4, 16, 11), line(16, 21, 16, 28), line(4, 16, 11, 16), line(21, 16, 28, 16)]) k.old(d); k.solid(circle(16, 16, 3.6)); }],
  region: ['draw', (k) => { k.plate(poly(5, 5, 19, 5, 19, 13, 27, 13, 27, 26, 5, 26), 'made'); k.pick(5, 5); k.pick(27, 26); }],
  'rev-cloud': ['draw', (k) => k.shape(cloud(6, 9, 20, 14, 4, 3))],
  wipeout: ['draw', (k) => { for (const y of [9, 16, 23]) k.old(line(4, y, 28, y)); k.pen(poly(10, 6, 24, 10, 21, 25, 8, 21), 'made', 1.7); k.solid(poly(11, 7.4, 22.9, 10.8, 20.2, 23.7, 9.2, 20.2), 'halo'); }],
  hatch: ['draw', (k) => { k.plate(rect(5, 5, 22, 22)); for (const d of k.small ? [[5, 16, 16, 5], [5, 27, 27, 5], [16, 27, 27, 16]] : [[5, 12, 12, 5], [5, 19.5, 19.5, 5], [5, 27, 27, 5], [12.5, 27, 27, 12.5], [20, 27, 27, 20]]) k.dim(line(...d)); k.old(rect(5, 5, 22, 22)); }],
  gradient: ['draw', (k) => { k.plate(rect(5, 5, 22, 22)); for (const [x, w] of [[7.6, 0.6], [11, 1.6], [15.2, 2.8], [20.4, 5.2]]) k.solid(rect(x, 6.6, w, 18.8)); k.old(rect(5, 5, 22, 22)); }],
  boundary: ['draw', (k) => { k.solid(rect(9, 9, 14, 14), 'made-fill'); for (const d of [line(9, 3, 9, 29), line(23, 3, 23, 29), line(3, 9, 29, 9), line(3, 23, 29, 23)]) k.thin(d); k.made(rect(9, 9, 14, 14)); k.pick(16, 16); }],
  // Text and tables
  text: ['annotate', (k) => { letterA(k, 7, 24, 18, 19, 'made', 2.7); k.guide(line(3, 28, 29, 28)); k.pick(4.5, 28); }],
  'm-text': ['annotate', (k) => {
    k.plate(rect(4, 5, 24, 22, 1.5));
    letterA(k, 8, 17, 7, 8.5, 'made', k.small ? 1.9 : 1.9);
    for (const [a, y, b] of [[18.5, 10, 24.5], [18.5, 14, 24.5], [8, 20.5, 24.5], [8, 23.8, 18]]) k.pen(line(a, y, b, y), 'ink', 1.2);
    k.pick(4, 5); k.pick(28, 27);
  }],
  table: ['annotate', (k) => {
    k.plate(rect(4, 5, 24, 22, 1)); k.solid(rect(4, 5, 24, 6));
    for (const d of [line(4.8, 16.3, 27.2, 16.3), line(4.8, 21.6, 27.2, 21.6), line(12, 12, 12, 26.2), line(20, 12, 20, 26.2)]) k.pen(d, 'old', 1.2);
  }],
  'find-text': ['annotate', (k) => { k.made(line(20.5, 20.5, 27, 27)); k.plate(circle(13.5, 13.5, 8.8)); letterA(k, 10, 17.4, 7, 8, 'made', 1.7); }],
  'text-style': ['annotate', (k) => { letterA(k, 3.5, 25, 17, 19, 'ink', 2.6); brush(k, 14, 29.5, 0.68); }],
  // Dimensions
  dimension: ['dimension', (k) => { k.plate(rect(6, 18.5, 20, 9) + holes(k, circle(11, 23, 1.9) + circle(21, 23, 1.9))); k.thin(line(6, 4, 6, 16)); k.thin(line(26, 4, 26, 16)); k.dim(line(9, 10, 23, 10)); k.tip(6.6, 10, -1, 0); k.tip(25.4, 10, 1, 0); }],
  'dim-aligned': ['dimension', (k) => { k.old(line(9, 28, 29, 14)); k.thin(line(7.6, 26, 2.7, 19)); k.thin(line(27.6, 12, 22.7, 5)); k.dim(line(6.2, 18.7, 21.6, 7.9)); k.tip(4, 20.3, -20, 14); k.tip(23.8, 6.3, 20, -14); }],
  'dim-radius': ['dimension', (k) => { k.plate(circle(14, 18, 10.8)); k.dim(line(14, 18, 27.5, 4.5)); k.tip(21.6, 10.4, 1, -1); k.snap(14, 18); }],
  'dim-jogged': ['dimension', (k) => { k.old('M3 14A18 18 0 0 1 29 14'); k.dim(line(16, 29.5, 16, 23, 11.5, 21, 20.5, 17, 16, 15, 16, 12)); k.tip(16, 9.4, 0, -1); }],
  'dim-diameter': ['dimension', (k) => { k.plate(circle(16, 16, 11.8)); k.dim(line(9, 23, 23, 9)); k.tip(24.3, 7.7, 1, -1); k.tip(7.7, 24.3, -1, 1); k.snap(16, 16); }],
  'dim-angular': ['dimension', (k) => { k.old(line(28.5, 26.5, 5, 26.5, 21.5, 5)); k.dim('M20.8 22.5A16 16 0 0 0 16.8 15.6'); k.tip(21, 26, 0, 1); k.tip(14.6, 13.6, -0.8, -0.62); k.pick(5, 26.5); }],
  'dim-arc': ['dimension', (k) => { k.old('M6.5 26A18 18 0 0 1 25.5 26'); k.thin(line(5.6, 23.4, 2, 15.6)); k.thin(line(26.4, 23.4, 30, 15.6)); k.dim('M5.8 15.2A26 26 0 0 1 26.2 15.2'); k.tip(3, 17, -0.86, 0.52); k.tip(29, 17, 0.86, 0.52); }],
  'dim-ordinate': ['dimension', (k) => { k.guide(line(4.5, 4, 4.5, 27.5, 28, 27.5)); k.plate(circle(13, 19, 4)); k.dim(line(13, 19, 13, 11, 18, 6, 28, 6)); k.pick(13, 19); k.snap(4.5, 27.5); }],
  'dim-baseline': ['dimension', (k) => { k.old(line(5, 4, 5, 28)); k.thin(line(17, 4, 17, 14)); k.thin(line(27, 15, 27, 28)); k.dim(line(8, 9, 14, 9)); k.tip(5.8, 9, -1, 0); k.tip(16.4, 9, 1, 0); k.dim(line(8, 21, 24, 21)); k.tip(5.8, 21, -1, 0); k.tip(26.4, 21, 1, 0); }],
  'dim-continue': ['dimension', (k) => { k.plate(rect(4, 19.5, 24, 8)); for (const x of [4, 16, 28]) k.thin(line(x, 4, x, 16.5)); k.pen(line(6, 10, 14, 10), 'old', 1.7); k.tip(4.6, 10, -1, 0, 'old'); k.tip(15.4, 10, 1, 0, 'old'); k.dim(line(18, 10, 26, 10)); k.tip(16.6, 10, -1, 0); k.tip(27.4, 10, 1, 0); }],
  'dim-quick': ['dimension', (k) => { for (const x of [4, 15, 28]) k.thin(line(x, 4, x, 15)); k.dim(line(4, 9, 28, 9)); for (const x of [4, 15, 28]) k.solid(circle(x, 9, 1.2)); bolt(k, 14, 13); }],
  'dim-style': ['dimension', (k) => { k.thin(line(4, 4, 4, 17)); k.thin(line(27, 4, 27, 17)); k.pen(line(7, 9.5, 24, 9.5), 'ink', 1.7); k.tip(4.6, 9.5, -1, 0, 'ink'); k.tip(26.4, 9.5, 1, 0, 'ink'); brush(k, 9, 29.5, 0.68); }],
  // Leaders
  leader: ['annotate', (k) => { leader(k); k.dim(line(6.5, 24.5, 13, 10, 17, 10)); k.tip(4, 29, -0.42, 0.9); }],
  'leader-add': ['annotate', (k) => { leader(k); k.old(line(6, 24, 13, 10, 17, 10)); k.tip(3.6, 28.6, -0.42, 0.9, 'old'); k.dim(line(13, 10, 16.4, 24)); k.tip(17.4, 28.8, 0.24, 0.97); plus(k, 25.5, 24.5); }],
  'leader-remove': ['annotate', (k) => { leader(k); k.old(line(6, 24, 13, 10, 17, 10)); k.tip(3.6, 28.6, -0.42, 0.9, 'old'); k.gone(line(13, 11, 17, 28)); cross(k, 25.5, 24.5); }],
  'leader-align': ['annotate', (k) => { k.guide(line(18, 2, 18, 30)); for (const y of [4, 18.5]) { k.plate(rect(18, y, 11, 9, 1)); k.thin(line(20.8, y + 4.5, 26.2, y + 4.5)); k.dim(line(8, y + 8.5, 13, y + 4.5, 18, y + 4.5)); k.tip(4.4, y + 11, -0.8, 0.6); } }],
  // Modify
  move: ['modify', (k) => { k.ghost(rect(3, 16, 13, 12.5)); if (!k.small) k.ghost(circle(9.5, 22.2, 2.8)); k.plate(rect(16, 3.5, 12.5, 12.5) + holes(k, circle(24, 8, 2)), 'made'); k.arrow(8.5, 23, 20.5, 11.4); }],
  copy: ['modify', (k) => { k.plate(rect(4, 4, 16, 16, 1.5) + holes(k, circle(8.2, 8.2, 1.7))); k.plate(rect(12, 12, 16, 16, 1.5) + holes(k, circle(16.2, 16.2, 1.7)), 'made'); }],
  rotate: ['modify', (k) => { k.plate(poly(11, 13, 20, 11, 22, 20, 13, 22)); k.made('M26.5 13.5A11.4 11.4 0 1 1 19 5.2'); k.tip(23.5, 6.3, 1, 0.25); }],
  scale: ['modify', (k) => { k.ghost(rect(5, 5, 22, 22)); k.plate(rect(5, 16, 11, 11)); k.arrow(14, 18, 25, 7); }],
  mirror: ['modify', (k) => { k.guide(line(16, 3, 16, 29)); k.plate(poly(12.5, 7, 12.5, 24, 3.5, 24)); k.plate(poly(19.5, 7, 19.5, 24, 28.5, 24), 'made'); }],
  offset: ['modify', (k) => { k.old('M5 27L5 17A12 12 0 0 1 17 5L27 5'); k.made('M13 27L13 19A6 6 0 0 1 19 13L27 13'); if (!k.small) k.arrow(8.5, 8.5, 15.4, 15.4); }],
  trim: ['modify', (k) => { k.old(line(20, 3.5, 20, 28.5)); k.made(line(4, 16, 20, 16)); k.gone(line(22.5, 16, 29, 16)); if (!k.small) k.pick(20, 16); }],
  extend: ['modify', (k) => { k.old(line(27, 3.5, 27, 28.5)); k.old(line(4, 16, 13, 16)); k.made(line(13, 16, 21, 16)); k.tip(26, 16, 1, 0); k.pick(13, 16); }],
  fillet: ['modify', (k) => { k.ghost(line(6, 14, 6, 26, 18, 26)); k.old(line(6, 4, 6, 13)); k.old(line(19, 26, 28, 26)); k.made('M6 13A13 13 0 0 0 19 26'); k.pick(6, 13); k.pick(19, 26); }],
  chamfer: ['modify', (k) => { k.ghost(line(6, 14, 6, 26, 18, 26)); k.old(line(6, 4, 6, 13)); k.old(line(19, 26, 28, 26)); k.made(line(6, 13, 19, 26)); k.pick(6, 13); k.pick(19, 26); }],
  array: ['modify', (k) => { for (const y of [4.4, 13.2, 22]) for (const x of [4.4, 13.2, 22]) k.plate(rect(x, y, 5.6, 5.6, 0.6), x === 4.4 && y === 22 ? 'old' : 'made'); }],
  'array-polar': ['modify', (k) => { k.ghost(circle(16, 16, 10.5)); for (let i = 0; i < 6; i++) { const t = (i * Math.PI) / 3 - Math.PI / 2; k.plate(circle(16 + 10.5 * Math.cos(t), 16 + 10.5 * Math.sin(t), 3.1), i ? 'made' : 'old'); } k.snap(16, 16); }],
  stretch: ['modify', (k) => { k.old(line(18, 9, 4, 9, 4, 23, 18, 23)); k.made(line(18, 9, 28, 9, 28, 23, 18, 23)); k.guide(line(18, 4, 18, 28)); k.arrow(12, 16, 24.5, 16); }],
  break: ['modify', (k) => { k.made(line(3.5, 20, 12, 20)); k.made(line(20, 20, 28.5, 20)); k.gone(line(13.5, 20, 19, 20)); k.old(line(15, 5, 12.6, 12.5)); k.old(line(21, 5, 18.6, 12.5)); }],
  join: ['modify', (k) => { k.old(line(3.5, 21, 12, 16)); k.old(line(20, 16, 28.5, 21)); k.made(line(12, 16, 20, 16)); k.pick(12, 16); k.pick(20, 16); if (!k.small) k.guide(line(16, 6, 16, 12)); }],
  lengthen: ['modify', (k) => { k.old(line(4, 20, 15, 20)); k.made(line(15, 20, 23, 20)); k.tip(28, 20, 1, 0); k.thin(line(4, 8, 4, 13)); k.thin(line(27, 8, 27, 13)); k.thin(line(4, 10.5, 27, 10.5)); k.pick(15, 20); }],
  explode: ['modify', (k) => { k.plate(rect(12, 12, 8, 8)); for (const a of [[10, 10, 4, 4], [22, 10, 28, 4], [10, 22, 4, 28], [22, 22, 28, 28]]) k.arrow(...a); }],
  erase: ['modify', (k) => { k.old(line(4, 26.5, 28, 26.5)); k.plate(poly(17, 5, 26, 12, 17, 24, 11, 24, 6.5, 20), 'made'); k.dim(line(11, 13.2, 21, 20)); }],
  'match-properties': ['modify', (k) => { k.plate(poly(20, 4, 27.5, 11.5, 18.5, 18.5, 13, 13)); k.plate(poly(13, 13, 18.5, 18.5, 14, 25.5, 4.5, 27.5, 6.5, 18), 'made'); k.dim(line(9.5, 21, 13, 18.2)); }],
  // Blocks
  blocks: ['block', (k) => { k.plate(rect(4, 4, 10.5, 10.5, 1)); k.plate(circle(23, 9.2, 5.3)); k.plate(poly(9.2, 17.5, 15, 28, 3.5, 28)); k.plate(rect(17.7, 17.7, 10.5, 10.5, 1), 'made'); }],
  'block-create': ['block', (k) => { k.plate(rect(4, 4, 24, 24, 2), 'made'); k.plate(rect(8, 13.5, 10, 9.5)); k.plate(circle(20.5, 11.5, 4)); k.pick(4, 28); }],
  'block-insert': ['block', (k) => { k.old(line(3.5, 21, 3.5, 28.5, 28.5, 28.5, 28.5, 21)); k.plate(rect(8, 3, 16, 11, 1) + holes(k, circle(16, 8.5, 2.6)), 'made'); k.arrow(16, 15.5, 16, 25.5); }],
  'block-edit': ['block', (k) => { k.plate(rect(4, 4, 21, 21, 2)); k.old(circle(11.2, 11.2, 3.4)); if (!k.small) k.thin(line(18, 7.5, 21.5, 7.5)); pencil(k, 11.5, 29, 1.05); }],
  'attribute-define': ['block', (k) => { k.plate('M3.5 16L10 7L28.5 7L28.5 25L10 25Z' + circle(9.8, 16, 1.7)); letterA(k, 14.8, 21.5, 10, 11, 'made', 2.1); }],
  // Layers
  layers: ['layer', (k) => { for (const [y, role] of [[22, 'old'], [16.3, 'old'], [10.2, 'made']]) k.plate(poly(16, y - 5.6, 28, y, 16, y + 5.6, 4, y), role); }],
  'layer-properties': ['layer', (k) => { sheets(k); k.clear(rect(16.5, 14.5, 13, 15, 1.4), 2.6); k.plate(rect(16.5, 14.5, 13, 15, 1.4)); [['pick', 18.3], ['made', 22], ['snap', 25.7]].forEach(([role, y]) => { k.solid(rect(18.8, y - 1, 2, 2), role); k.pen(line(23, y, 27, y), 'ink', 1.2); }); }],
  'layer-off': ['layer', (k) => { sheets(k); bulb(k, 23.5, 18, false); k.pen(line(17, 27, 29.5, 13), 'halo', 4.4); k.pen(line(17, 27, 29.5, 13), 'gone', 2.2); }],
  'layer-on': ['layer', (k) => { sheets(k); bulb(k, 23.5, 18, true); }],
  'layer-isolate': ['layer', (k) => { for (const y of [22.5, 9.5]) k.ghost(poly(16, y - 5.4, 28, y, 16, y + 5.4, 4, y)); k.plate(poly(16, 10.4, 28.5, 16, 16, 21.6, 3.5, 16), 'made'); }],
  'layer-freeze': ['layer', (k) => { sheets(k); flake(k, 22.5, 22, 7); }],
  'layer-thaw': ['layer', (k) => { sheets(k); k.clear(circle(22.5, 22, 7), 1.6); k.solid(circle(22.5, 22, 3.4), 'light'); for (let i = 0; i < 8; i++) { const t = (i * Math.PI) / 4; k.pen(line(22.5 + 5.5 * Math.cos(t), 22 + 5.5 * Math.sin(t), 22.5 + 7.2 * Math.cos(t), 22 + 7.2 * Math.sin(t)), 'light', 1.7); } }],
  'layer-lock': ['layer', (k) => { sheets(k); padlock(k, 23, 20); }],
  'layer-unlock': ['layer', (k) => { sheets(k); padlock(k, 23, 20, true); }],
  'layer-match': ['layer', (k) => { sheets(k); brush(k, 14, 30, 0.7); }],
  'layer-current': ['layer', (k) => { sheets(k); k.pen(line(16.5, 23, 21, 27.5, 29, 17.5), 'halo', 5.4); k.pen(line(16.5, 23, 21, 27.5, 29, 17.5), 'snap', 2.8); }],
  'layer-previous': ['layer', (k) => { sheets(k); const d = 'M18.5 20L24 20A4.2 4.2 0 0 1 24 28.4L20 28.4'; k.pen(d, 'halo', 5); k.clear(poly(14.6, 20, 20, 16.2, 20, 23.8), 2.6); k.pen(d, 'pick', 2.2); k.tip(14.6, 20, -1, 0, 'pick'); }],
  // Constraints
  'constraint-auto': ['constraint', (k) => { k.old(rect(5, 7, 18, 18)); for (const [x, y] of [[5, 7], [23, 7], [5, 25]]) k.solid(rect(x - 1.8, y - 1.8, 3.6, 3.6)); k.clear(poly(23, 13, 15, 22, 20, 22, 18, 29.5, 27.5, 19.5, 22, 19.5), 2.6); bolt(k, 19, 13); }],
  coincident: ['constraint', (k) => { k.old(line(4, 6, 16, 19)); k.old(line(16, 19, 28, 11)); k.made(circle(16, 19, 5)); k.snap(16, 19); }],
  collinear: ['constraint', (k) => { k.guide(line(2, 29, 30, 3)); k.old(line(4.2, 27, 12.8, 19)); k.made(line(18, 14.1, 27.8, 5)); }],
  concentric: ['constraint', (k) => { k.old(circle(16, 16, 12)); k.made(circle(16, 16, 6.4)); k.snap(16, 16); }],
  fix: ['constraint', (k) => { k.old(line(3.5, 27.5, 17, 14)); k.old(line(17, 14, 17, 3.5)); padlock(k, 21, 17); }],
  parallel: ['constraint', (k) => { k.old(line(4, 21, 19, 4)); k.made(line(13, 28, 28, 11)); k.guide(line(11.5, 12.5, 20.5, 19.5)); }],
  perpendicular: ['constraint', (k) => { k.old(line(4, 26, 28, 26)); k.pen(line(16, 19.5, 22.5, 19.5, 22.5, 26), 'pick', 1.5); k.made(line(16, 26, 16, 5)); }],
  horizontal: ['constraint', (k) => { k.ghost(line(5, 20, 26, 8)); k.made(line(5, 20, 27, 20)); k.pick(5, 20); k.pick(27, 20); }],
  vertical: ['constraint', (k) => { k.ghost(line(12, 27, 24, 6)); k.made(line(12, 27, 12, 5)); k.pick(12, 27); k.pick(12, 5); }],
  tangent: ['constraint', (k) => { k.plate(circle(13, 19, 9.2)); k.made(line(10, 3, 29, 22)); k.snap(19.5, 12.5); }],
  equal: ['constraint', (k) => { k.old(line(5, 6.5, 27, 6.5)); k.made(line(5, 25.5, 27, 25.5)); for (const y of [13.6, 18.4]) k.pen(line(11.5, y, 20.5, y), 'pick', 2.2); }],
  smooth: ['constraint', (k) => { k.old('M3.5 24C7 8 12 9 16 16'); k.made('M16 16C20 23 25 24 28.5 8'); k.guide(line(11.5, 8.2, 20.5, 23.8)); k.snap(16, 16); }],
  symmetric: ['constraint', (k) => { k.guide(line(16, 3, 16, 29)); k.old(line(11.5, 6, 5, 26)); k.made(line(20.5, 6, 27, 26)); k.pick(11.5, 6); k.pick(20.5, 6); }],
  'constraint-delete': ['constraint', (k) => { k.old(line(3.5, 21, 27, 21)); k.thin(line(12, 15, 18, 15, 18, 21)); k.old(line(12, 21, 12, 4)); cross(k, 24.5, 24.5, 4); }],
  parameters: ['constraint', (k) => { k.plate(rect(4, 5, 24, 22, 1.5)); k.pen('M15 9.4C12.4 8.6 11.6 10.4 11.2 13L9.8 22.8', 'made', 2.1); k.pen(line(8.2, 14, 14.6, 14), 'made', 1.8); k.pen(line(17, 14, 23.6, 22.6), 'ink', 2); k.pen(line(23.6, 14, 17, 22.6), 'ink', 2); }],
  // Selection, inquiry and aids
  select: ['select', (k) => k.cursor(9, 4, 2)],
  'select-objects': ['select', (k) => { k.parts.push({ d: rect(4, 4, 19, 17), fill: 'pick-fill', width: 0 }); k.pen(rect(4, 4, 19, 17), 'halo', 0); k.guide(rect(4, 4, 19, 17)); k.plate(rect(8, 8, 8, 8, 0.8)); k.cursor(16.5, 13, 1.35); }],
  'select-add': ['select', (k) => { k.guide(rect(4, 9, 17, 17)); k.plate(rect(7.5, 12.5, 9, 9, 0.8)); k.cursor(14.5, 15.5, 1.25); plus(k, 25, 7.5, 4.2); }],
  'select-lasso': ['select', (k) => { const d = 'M9 20C2 17 2 7 11 5C21 2.6 29 7 27 14C25.4 19 15 21.6 9 20Z'; k.parts.push({ d, fill: 'pick-fill', width: 0 }); k.guide(d); k.pen('M9 20C10.5 23 8 25 9 28.5', 'pick', 1.7); k.cursor(17, 12.5, 1.35); }],
  'quick-select': ['select', (k) => { k.plate(poly(3.5, 5, 23.5, 5, 16, 14, 16, 24, 11, 20.5, 11, 14), 'made'); k.cursor(17.5, 13.5, 1.35); }],
  measure: ['inquiry', (k) => { k.plate(poly(3.5, 21, 21, 3.5, 28.5, 11, 11, 28.5)); for (const [x, y, l] of [[7.5, 17, 3], [11, 13.5, 4.6], [14.5, 10, 3], [18, 6.5, 4.6]]) k.dim(line(x, y, x + l, y + l)); }],
  distance: ['inquiry', (k) => { k.guide(line(5, 26, 27, 26, 27, 6)); k.dim(line(8.8, 22.6, 23.2, 9.4)); k.tip(7, 24.2, -22, 20); k.tip(25, 7.8, 22, -20); k.pick(4.5, 26.5); k.pick(27.5, 5.5); }],
  area: ['inquiry', (k) => { const c = [5, 10, 17, 4.5, 27.5, 12, 23.5, 26.5, 8, 26.5]; k.plate(poly(...c), 'made'); for (let i = 0; i < c.length; i += 2) k.pick(c[i], c[i + 1]); }],
  list: ['inquiry', (k) => { k.plate(rect(5, 4, 22, 24, 1.8)); for (const [y, l] of [[10, 9], [16, 6.5], [22, 8]]) { k.pen(line(9, y, 12, y), 'made', 2.2); k.pen(line(15, y, 15 + l, y), 'ink', 1.5); } }],
  properties: ['inquiry', (k) => { k.plate(rect(5, 4, 22, 24, 1.8)); for (const [role, y, l] of [['made', 10, 8], ['pick', 16, 5.5], ['made', 22, 8]]) { k.solid(rect(8.5, y - 1.8, 3.6, 3.6, 0.6), role); k.pen(line(15.5, y, 15.5 + l, y), 'ink', 1.6); } }],
  'object-snap': ['aid', (k) => { k.old(line(4, 27, 16, 10, 28, 27)); k.pen(rect(11.2, 5.2, 9.6, 9.6), 'halo', 4); k.pen(rect(11.2, 5.2, 9.6, 9.6), 'snap', 2.3); }],
  ortho: ['aid', (k) => { k.arrow(8, 24, 8, 3.5); k.arrow(8, 24, 28.5, 24); k.pen(line(8, 17, 15, 17, 15, 24), 'made', 1.7); k.pick(8, 24); }],
  // Structures (the frame editor)
  support: ['structure', (k) => { k.old(line(4, 7, 28, 7)); k.plate(poly(16, 8, 24, 21, 8, 21), 'made'); k.old(line(4, 24.5, 28, 24.5)); for (const x of [8, 14, 20, 26]) k.thin(line(x, 24.5, x - 3, 28.5)); k.pick(16, 7); }],
  hinge: ['structure', (k) => { k.old(line(3, 24, 13, 18)); k.old(line(19, 14, 29, 8)); k.plate(circle(16, 16, 4.6), 'made'); if (!k.small) k.solid(circle(16, 16, 1.2)); }],
  load: ['structure', (k) => { k.plate(rect(3.5, 21.5, 25, 5)); for (const x of k.small ? [8, 24] : [7, 16, 25]) k.arrow(x, 5.5, x, 20, 'made'); k.dim(line(k.small ? 8 : 7, 5, k.small ? 24 : 25, 5)); }],
  // Buildings
  wall: ['building', (k) => { k.plate(poly(3, 13, 21, 4.5, 29, 8.5, 11, 17), 'made'); k.plate(poly(3, 13, 11, 17, 11, 28, 3, 24), 'made'); k.plate(poly(11, 17, 29, 8.5, 29, 19.5, 11, 28), 'made'); if (!k.small) { k.thin(line(11, 22.5, 29, 14)); k.thin(line(17, 14.2, 17, 19.6)); k.thin(line(23, 17, 23, 22.2)); } }],
  slab: ['building', (k) => { for (const x of k.small ? [6, 26] : [6, 16, 26]) k.old(line(x, x === 16 ? 23 : 18, x, x === 16 ? 29 : 25)); k.plate(poly(3, 13, 16, 6.5, 29, 13, 29, 16.5, 16, 23, 3, 16.5), 'made'); k.dim(line(3, 13, 16, 19.5, 29, 13)); k.dim(line(16, 19.5, 16, 23)); }],
  column: ['building', (k) => { k.plate(poly(4, 25, 16, 19.5, 28, 25, 16, 30)); k.plate(poly(10.5, 6, 16, 3.5, 21.5, 6, 21.5, 24.5, 16, 27, 10.5, 24.5), 'made'); k.dim(line(10.5, 6, 16, 8.5, 21.5, 6)); k.dim(line(16, 8.5, 16, 27)); }],
  beam: ['building', (k) => { k.plate(rect(4.5, 15, 5, 13)); k.plate(rect(22.5, 15, 5, 13)); k.plate(rect(2.5, 7.5, 27, 7.5), 'made'); if (!k.small) k.dim(line(2.5, 12, 29.5, 12)); }],
  door: ['building', (k) => { k.plate(rect(2, 21.5, 6, 5.5)); k.plate(rect(24, 21.5, 6, 5.5)); k.ghost('M24 21.5A16 16 0 0 0 8 5.5'); k.made(line(8, 21.5, 8, 5.5)); k.pick(8, 21.5); }],
  takeoff: ['building', (k) => { k.plate(rect(4, 3.5, 19, 25, 1.8)); for (const y of k.small ? [10, 18] : [9, 14.5, 20]) { k.pen(line(8, y, 10.5, y), 'made', 2.2); k.pen(line(13.5, y, 19, y), 'ink', 1.5); } k.clear(rect(16.5, 17.5, 12, 11, 1.2), 2.6); k.plate(poly(16.5, 21, 22.5, 18, 28.5, 21, 28.5, 26, 22.5, 29, 16.5, 26), 'made'); k.dim(line(16.5, 21, 22.5, 24, 28.5, 21)); k.dim(line(22.5, 24, 22.5, 29)); }],
  budget: ['building', (k) => { k.plate(rect(4, 3.5, 19, 25, 1.8)); for (const y of k.small ? [10, 18] : [9, 14.5, 20]) { k.pen(line(8, y, 12.5, y), 'ink', 1.5); k.pen(line(16, y, 19, y), 'made', 2.2); } k.clear(circle(22.5, 22.5, 6.6), 2.4); k.plate(circle(22.5, 22.5, 6.4), 'made'); k.pen('M25.4 19.9A3.8 3.8 0 1 0 25.4 25.1', 'ink', 1.5); k.pen(line(17.8, 21.6, 22.6, 21.6), 'ink', 1.2); k.pen(line(17.8, 23.5, 22.6, 23.5), 'ink', 1.2); }],
  'building-import': ['building', (k) => { building(k); k.clear(rect(18, 15, 11, 14, 1), 2.4); k.arrow(23.5, 14.5, 23.5, 28.5); }],
  'building-export': ['building', (k) => { building(k); k.clear(rect(18, 15, 11, 14, 1), 2.4); k.arrow(23.5, 28.8, 23.5, 14.8, 'made'); }],
  // Civil works
  'survey-points': ['civil', (k) => { for (const [x, y] of [[6, 24], [13, 13], [24, 22], [26, 8]]) { k.dim(line(x - 3, y, x + 3, y)); k.dim(line(x, y - 3, x, y + 3)); } k.guide(line(6, 24, 13, 13, 26, 8, 24, 22)); k.pick(13, 13); }],
  surface: ['civil', (k) => { k.plate(poly(3, 21, 11, 9, 20, 13, 14, 25), 'made'); k.plate(poly(11, 9, 22, 4.5, 20, 13), 'made'); k.plate(poly(22, 4.5, 29, 16, 20, 13), 'made'); k.plate(poly(20, 13, 29, 16, 14, 25), 'made'); k.dim(line(11, 9, 14, 25)); if (!k.small) for (const [x, y] of [[3, 21], [11, 9], [22, 4.5], [29, 16], [14, 25]]) k.pick(x, y); }],
  contours: ['civil', (k) => { k.old('M3 17C3 8 11 4 18 5C26 6 30 11 29 18C28 25 21 29 13 27.5C7 26.3 3 23 3 17Z'); k.made('M8.5 17C8.5 11.5 13 9 18 9.8C23 10.6 25 14 24 18C23 22 18.5 23.8 14 23C10.5 22.3 8.5 20.4 8.5 17Z'); k.plate('M13.5 16.6C13.8 14.6 16 13.8 17.8 14.6C19.6 15.4 19.6 17.6 18 18.6C16 19.8 13.2 18.8 13.5 16.6Z', 'made'); }],
  'surface-elevation': ['civil', (k) => { k.plate(poly(3, 25, 11, 14, 19, 19, 29, 11, 29, 28, 3, 28)); k.guide(line(19, 19, 19, 7)); k.plate(poly(13.5, 3, 24.5, 3, 19, 10), 'made'); k.pick(19, 19); }],
  earthwork: ['civil', (k) => { k.plate('M3 17C8 6 13 6 16 17Z', 'made'); k.parts.push({ d: 'M16 17C19 27 25 27 29 17Z', fill: 'pick-fill', stroke: 'pick', width: 1.7 }); k.old(line(2, 17, 30, 17)); }],
  alignment: ['civil', (k) => { k.ghost(line(3, 26, 15, 6, 29, 20)); k.made('M3 26L9.5 15.2C12.8 9.7 17 8.4 21 12L29 20'); k.pick(3, 26); k.pick(15, 6); k.pick(29, 20); }],
  'alignment-polyline': ['civil', (k) => { k.old(line(3, 19, 11, 6, 20, 14, 28, 5)); k.made('M4 28L10 19C12.4 15.6 15 15.4 18 18.2C21.4 21.4 23.6 21 26 18L29 14.4'); }],
  stations: ['civil', (k) => { k.made('M3 25C10 25 12 18 16 14C20 10 24 9 29 9'); for (const [x, y, u, v] of [[8, 23.4, 2, 4.4], [15, 15, 3.6, 3.2], [23.5, 9.8, 1.4, 4.6]]) k.old(line(x - u, y - v, x + u, y + v)); if (!k.small) { k.pen(line(5, 9, 11, 9), 'ink', 1.6); k.pen(line(5, 5.4, 9, 5.4), 'ink', 1.6); } }],
  'station-offset': ['civil', (k) => { k.old('M3 27C10 27 14 20 17 14C20 8 24 5 29 5'); k.guide(line(15, 18, 25.5, 23.5)); k.snap(15, 18); k.pick(25.5, 23.5); }],
  profile: ['civil', (k) => { k.thin(line(4, 3.5, 4, 28, 29, 28)); if (!k.small) for (const y of [10, 16, 22]) k.ghost(line(4, y, 29, y)); k.made('M5 24L12 16C15 12.6 18 12.6 21 15L28 8'); k.pick(12, 16); k.pick(21, 15); }],
  'profile-elevation': ['civil', (k) => { k.thin(line(4, 3.5, 4, 28, 29, 28)); k.old('M5 23C11 21 13 10 18 10C23 10 24 16 29 17'); k.guide(line(18, 28, 18, 10, 4, 10)); k.pick(18, 10); }],
  'ground-profile': ['civil', (k) => { k.thin(line(4, 3.5, 4, 28)); k.plate('M4 22C8 20 10 11 15 11C20 11 22 18 29 14L29 28L4 28Z', 'made'); }],
  'cross-section': ['civil', (k) => { k.ghost(line(2.5, 11, 10, 8, 18, 12, 29.5, 7)); k.plate(poly(3, 22, 9, 16, 23, 16, 29, 22, 29, 27, 3, 27)); k.made(line(9, 16, 16, 14.6, 23, 16)); if (!k.small) k.guide(line(16, 4, 16, 28)); }],
  corridor: ['civil', (k) => { k.plate(poly(2.5, 28, 11, 5, 21, 5, 29.5, 28)); k.plate(poly(8, 28, 13.5, 5, 18.5, 5, 24, 28), 'made'); for (const [a, b] of [[8, 11], [15, 18.6], [23, 27.6]]) k.pen(line(16, a, 16, b), 'halo', 1.8); }],
  superelevation: ['civil', (k) => { k.guide(line(3, 22, 29, 22)); k.plate(poly(4, 22, 28, 12, 28, 17, 4, 27), 'made'); k.pen('M23 22A19 19 0 0 0 21.6 14.8', 'pick', 1.7); k.pick(4, 22); }],
  'section-views': ['civil', (k) => { for (const [x, y] of [[3, 4], [17, 4], [3, 17.5], [17, 17.5]]) { k.plate(rect(x, y, 12, 10.5, 1)); k.pen(line(x + 2, y + 7.4, x + 4.4, y + 4.6, x + 7.6, y + 4.6, x + 10, y + 7.4), 'made', 1.8); } }],
  'design-check': ['civil', (k) => { k.old('M3 24L9.5 13.2C12.8 7.7 17 6.4 21 10L28 17'); k.pen(line(14.5, 22.5, 19.5, 27.5, 28.5, 17.5), 'halo', 5.4); k.pen(line(14.5, 22.5, 19.5, 27.5, 28.5, 17.5), 'snap', 2.8); }],
  'pipe-network': ['civil', (k) => { for (const d of [line(6, 8, 16, 16), line(26, 7, 16, 16), line(16, 16, 16, 27)]) k.pen(d, 'made', 3.4); for (const [x, y] of [[6, 7.5], [26, 7.5], [16, 16], [16, 26.5]]) k.plate(circle(x, y, 3.4)); }],
  'pipe-analyze': ['civil', (k) => { k.plate(rect(3, 10, 26, 12, 1), 'made'); k.parts.push({ d: rect(3.8, 16, 24.4, 5.2), fill: 'pick-fill', width: 0 }); k.arrow(7, 18.6, 25, 18.6); k.old(line(3, 7.5, 3, 24.5)); k.old(line(29, 7.5, 29, 24.5)); }],
  'pipe-size': ['civil', (k) => { k.plate(circle(13, 16, 10), 'made'); k.plate(circle(13, 16, 6.4)); k.dim(line(28, 9, 28, 23)); k.tip(28, 6, 0, -1); k.tip(28, 26, 0, 1); }],
  'pipe-profile': ['civil', (k) => { k.ghost(line(3, 7, 12, 5, 21, 8, 29, 6)); k.plate(rect(4, 8, 5, 12)); k.plate(rect(23, 9, 5, 18)); k.pen(line(9, 17, 23, 23.4), 'made', 4.2); }],
  'terrain-import': ['civil', (k) => { terrain(k); k.clear(rect(18, 15, 11, 14, 1), 2.4); k.arrow(23.5, 14.5, 23.5, 28.5); }],
  'terrain-export': ['civil', (k) => { terrain(k); k.clear(rect(18, 15, 11, 14, 1), 2.4); k.arrow(23.5, 28.8, 23.5, 14.8, 'made'); }],
};
