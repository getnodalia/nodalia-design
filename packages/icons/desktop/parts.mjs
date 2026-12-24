// The pieces the desktop's icons share: signals, batteries, badges and the marks of a state. Same
// grammar and grid as the suite icons (suite/kit.mjs); `dim` is a piece shown faint, the part of a
// signal that is missing, and `state` the colour the desktop gives it: error, warning or success.
import { H, L, P, ci, r4, rp, rr } from '../suite/kit.mjs';
import { DRAWINGS } from '../suite/icons.mjs';

const SUITE = Object.assign({}, ...Object.values(DRAWINGS));

/** A suite icon's pieces, to use as they are or to build on. */
export function suite(name) {
  const pieces = SUITE[name];
  if (!pieces) throw new Error(`the suite has no icon called ${name}`);
  return pieces;
}

const f = (n) => Number(n.toFixed(3));
/** An arc about (x, y), `half` degrees to each side of `at` (0 is right, -90 is up). */
export function bow(x, y, r, half, at = -90) {
  const point = (deg) => `${f(x + r * Math.cos((deg * Math.PI) / 180))} ${f(y + r * Math.sin((deg * Math.PI) / 180))}`;
  return `M${point(at - half)}A${r} ${r} 0 ${half > 90 ? 1 : 0} 1 ${point(at + half)}`;
}
const dim = (pieces) => pieces.map((piece) => (piece.kind === 'H' ? piece : { ...piece, dim: true }));
export const faint = dim;

/** Struck through: off, or not allowed. */
export const off = (pieces) => [...pieces, L('M3.5 3.5l17 17', 'n', { w: 2.4 })];
/** A small mark at the lower right corner that says what state the thing is in. */
const badge = (glyph, state) => (pieces) => [...pieces, P(ci(18, 18, 4.9), 'n', { state, badge: true }), H(glyph, { w: 1.7, badge: true })];
export const alert = badge('M18 15.6v2.6M18 20.5h.01', 'warning');
export const gone = badge('M16.3 16.3l3.4 3.4M19.7 16.3l-3.4 3.4');
export const failed = badge('M16.3 16.3l3.4 3.4M19.7 16.3l-3.4 3.4', 'error');
export const added = badge('M18 15.4v5.2M15.4 18h5.2');
export const done = badge('M15.9 18.2l1.6 1.6 2.7-3.2', 'success');
export const locked = (pieces) => [...pieces, L('M16.1 16.5v-1.4a1.9 1.9 0 0 1 3.8 0v1.4', 'n', { w: 1.6, g: 'lock' }), P(rr(14, 16.5, 8, 6, 1.6), 'n', { g: 'lock' })];
/** Still working on it: three dots. */
export const busy = (pieces) => [...pieces, P(ci(12.6, 20.6, 1.6) + ci(17, 20.6, 1.6) + ci(21.4, 20.6, 1.6), 'n')];

/** Wi-Fi with its dot and `lit` of its three waves. */
export const wifi = (lit) => [
  ...[5.1, 9.3, 13.5].map((r, i) => L(bow(12, 19.4, r, 44), 'b', { w: 2.6, dim: i >= lit })),
  P(ci(12, 19.4, 2.1), 'n', { dim: lit < 0 }),
];
/** Four mobile bars, `lit` of them full. */
export const bars = (lit) => [6, 10.7, 15.4, 20].map((h, i) => P(rr(1.75 + i * 5.5, 22 - h, 4, h, 1.3), i === 3 ? 'n' : 'b', { dim: i >= lit }));

const CASE = [P(rr(1.5, 6, 18.5, 12, 3.75)), H(rr(3.6, 8.1, 14.3, 7.8, 1.9), { solid: true }), P(rr(21.2, 9.5, 1.8, 5, .9))];
const LOW = (level) => (level <= 10 ? 'error' : level <= 20 ? 'warning' : undefined);
/** A battery `level` per cent full. */
export const battery = (level) => {
  const w = Math.max(1.8, (11.3 * level) / 100);
  return level > 0 ? [...CASE, P(rr(5.1, 9.6, w, 4.8, Math.min(1, w / 2)), 'n', { flush: true, state: LOW(level) })] : CASE;
};
export const BOLT = 'M12.6 3.2L6.9 12.6c-.35.6.05 1.3.75 1.3h2.5l-1.1 6c-.2 1 1.1 1.6 1.7.8l6.2-9c.4-.6 0-1.35-.75-1.35h-2.7l1.15-6.25c.2-1-1.1-1.7-1.75-.9z';
export const charging = (level) => [...battery(level), P(BOLT, 'n')];
export const PLUG = [L('M8.6 5v3.5M13.4 5v3.5', 'n', { w: 1.9, g: 'plug' }), P(r4(6, 8.2, 10, 6.3, 1, 1, 4, 4), 'n', { g: 'plug' }), L('M11 14v5', 'n', { w: 2, g: 'plug' })];
export const plugged = (level) => [...battery(level), ...PLUG];

export const SPEAKER = suite('mute')[0];
/** A speaker with `lit` of its two waves. */
export const volume = (lit) => [SPEAKER, L('M16.9 9.2a4.25 4.25 0 0 1 0 5.6', 'n', { dim: lit < 1 }), L('M19.9 6a8.8 8.8 0 0 1 0 12', 'n', { dim: lit < 2 })];

const [STAND] = suite('microphone');
/** A microphone filled up to `level`, from 0 to 1. */
export const microphone = (level) => {
  const top = 1.75 + 13 * (1 - level);
  const capsule = P(rr(8.25, 1.75, 7.5, 13, 3.75), 'n', { g: 'mic', dim: level < 1 });
  return [STAND, capsule, ...(level > 0 && level < 1 ? [P(r4(8.25, top, 7.5, 14.75 - top, .4, .4, 3.75, 3.75), 'n', { g: 'mic' })] : [])];
};

export const bluetooth = [L('M6 7.25l12 9.5-6 4.75v-19l6 4.75L6 16.75', 'b', { w: 2.4 })];

/** A sheet with a folded corner and room for a mark. */
export const page = (...mark) => [
  P('M6.25 2h5.5a1 1 0 0 1 1 1v4.5a3 3 0 0 0 3 3h4a1 1 0 0 1 1 1V19a3 3 0 0 1-3 3H6.25a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z'),
  P('M14.25 3.1c0-.9 1-1.3 1.7-.7l4.3 4.9c.6.7.2 1.7-.7 1.7h-3.8a1.5 1.5 0 0 1-1.5-1.5z', 'n'),
  ...mark,
];
/** A folder whose front carries a mark cut out of it. */
export const folder = (...mark) => [...suite('folder'), ...mark];
/** A round face: its eyes and its mouth are cut out. */
export const face = (...cuts) => [P(ci(12, 12, 9.75), 'n'), ...cuts];
export const EYES = H(ci(8.5, 9.8, 1.5) + ci(15.5, 9.8, 1.5), { solid: true });

export const triangle = (x, y, w, h, to) => {
  const by = { right: [[x, y], [x + w, y + h / 2], [x, y + h]], left: [[x + w, y], [x + w, y + h], [x, y + h / 2]], down: [[x, y], [x + w, y], [x + w / 2, y + h]], up: [[x + w / 2, y], [x + w, y + h], [x, y + h]] }[to];
  return rp(by, 1.5);
};
