// What the suite icons are drawn with. The grammar comes from the Nodalia mark: solid pieces, a
// constant joint between them, and one piece, the node, that carries the colour.
//
// An icon is a list of pieces, back to front, on a 24 grid with a 2 margin:
//   P(d, role, options)  a solid piece
//   L(d, role, options)  a stroked piece, round caps and joins
//   H(d, options)        a hole in the pieces before it
// Roles: 'b' the body, 's' a second body, 'n' the node.
// Options: `tint` the colour of the piece in the Color finish; `turn` degrees about the centre;
// `g` pieces of one group touch, with no joint between them; `w` a stroke's width; `dash`; `flush`
// the piece sits in a hole and opens no joint of its own. For a hole: `solid` cuts the inside of
// the path instead of a stroke along it, `node` cuts only the node, `tint` fills it in Color.

/** The joint between two pieces. */
export const GAP = 1.5;
/** The width of a stroked piece. */
export const STROKE = 2.6;

/** The colours of the pieces in the Color finish, as [light, dark]. `accent` is the app's own. */
export const TINTS = {
  accent: null,
  slate: ['#38415A', '#C3CBDC'],
  steel: ['#9AA5BA', '#77839B'],
  blue: ['#2766E3', '#6EA4FF'],
  sky: ['#7FB2F5', '#4C82CE'],
  green: ['#1C9A63', '#45C98C'],
  mint: ['#8AD0AE', '#3D7D62'],
  amber: ['#F0A51E', '#F6BC4C'],
  coral: ['#EA5140', '#FF7F6B'],
  rose: ['#F2A094', '#C9685C'],
  violet: ['#6D49D8', '#A58BFF'],
  lilac: ['#B9A5F3', '#6F5BB8'],
  teal: ['#0E858C', '#3BC2C9'],
  cyan: ['#0A93A6', '#46CBDB'],
  red: ['#DE3F45', '#FF7A7D'],
  peach: ['#EDB899', '#8E5A40'],
  mist: ['#C9D0DD', '#5A647A'],
};
/** The ink of the Node finish and its quieter second, as [light, dark]. */
export const INK = ['#1D212D', '#E8EBF2'];
export const SECOND = ['#949CAE', '#8B93A5'];
/** The finish each suite uses, and an accent to show it with. */
export const SUITES = {
  creator: { finish: 'node', accent: ['#6D49D8', '#A58BFF'] },
  office: { finish: 'color', accent: ['#2766E3', '#6EA4FF'] },
  engineering: { finish: 'color', accent: ['#B26027', '#F3A06C'] },
  enterprise: { finish: 'node', accent: ['#0E858C', '#3BC2C9'] },
  system: { finish: 'node', accent: ['#0A93A6', '#46CBDB'] },
};

export const P = (d, role = 'b', options = {}) => ({ kind: 'P', d, role, ...options });
export const L = (d, role = 'b', options = {}) => ({ kind: 'L', d, role, ...options });
export const H = (d, options = {}) => ({ kind: 'H', d, ...options });
/** Tools held in the hand lean the same way. */
export const TILT = { turn: 45 };

const f = (n) => Number(n.toFixed(3));

/** A rounded rectangle. */
export const rr = (x, y, w, h, r) => r4(x, y, w, h, r, r, r, r);
/** A rectangle with a radius per corner: top left, top right, bottom right, bottom left. */
export const r4 = (x, y, w, h, a, b, c, d) =>
  `M${f(x + a)} ${f(y)}H${f(x + w - b)}A${b} ${b} 0 0 1 ${f(x + w)} ${f(y + b)}V${f(y + h - c)}A${c} ${c} 0 0 1 ${f(x + w - c)} ${f(y + h)}H${f(x + d)}A${d} ${d} 0 0 1 ${f(x)} ${f(y + h - d)}V${f(y + a)}A${a} ${a} 0 0 1 ${f(x + a)} ${f(y)}z`;
/** A circle. */
export const ci = (x, y, r) => `M${f(x - r)} ${f(y)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`;
/** A polygon with rounded corners: `[x, y, radius]` each, `radius` when one gives none. */
export function rp(points, radius = 1) {
  const n = points.length;
  let d = '';
  points.forEach(([x, y, r = radius], i) => {
    const [p, q] = [points[(i + n - 1) % n], points[(i + 1) % n]];
    const [a, b] = [[p[0] - x, p[1] - y], [q[0] - x, q[1] - y]];
    const [la, lb] = [Math.hypot(...a), Math.hypot(...b)];
    const half = Math.acos(Math.max(-1, Math.min(1, (a[0] * b[0] + a[1] * b[1]) / (la * lb)))) / 2;
    const reach = Math.min(r / Math.tan(half), la / 2, lb / 2);
    const bend = f(reach * Math.tan(half));
    const sweep = a[0] * b[1] - a[1] * b[0] < 0 ? 1 : 0;
    d += `${i ? 'L' : 'M'}${f(x + (a[0] / la) * reach)} ${f(y + (a[1] / la) * reach)}A${bend} ${bend} 0 0 ${sweep} ${f(x + (b[0] / lb) * reach)} ${f(y + (b[1] / lb) * reach)}`;
  });
  return `${d}z`;
}
/** A convex polygon, clockwise on screen, moved in by `by`. */
export function inset(points, by) {
  const n = points.length;
  const sides = points.map(([x, y], i) => {
    const q = points[(i + 1) % n];
    const [dx, dy] = [q[0] - x, q[1] - y];
    const l = Math.hypot(dx, dy);
    return { x: x - (dy / l) * by, y: y + (dx / l) * by, dx, dy };
  });
  return sides.map((b, i) => {
    const a = sides[(i + n - 1) % n];
    const t = ((b.x - a.x) * b.dy - (b.y - a.y) * b.dx) / (a.dx * b.dy - a.dy * b.dx);
    return [f(a.x + a.dx * t), f(a.y + a.dy * t)];
  });
}
