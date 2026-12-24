// Turns the suite drawings into plain filled shapes, the joints and holes already cut out of them,
// so every toolkit draws the same icon with nothing but polygons: no masks, no strokes.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { face, grow, rings, stroke, subtract, union } from './geometry.mjs';
import { DRAWINGS } from './icons.mjs';
import { GAP, INK, SECOND, STROKE, SUITES, TINTS } from './kit.mjs';

const ROLE = { b: 'body', s: 'second', n: 'node' };
/** How far a filled hole runs under the piece around it, so no seam shows between them. */
const UNDERLAP = 0.3;

const covers = (piece, extra = 0) => {
  if (piece.kind === 'L') return stroke(piece.d, (piece.w ?? STROKE) + 2 * extra, { degrees: piece.turn, dash: piece.dash });
  const shape = face(piece.d, piece.turn);
  return extra ? grow(shape, extra) : shape;
};
const hole = (piece) => (piece.solid ? face(piece.d, piece.turn) : stroke(piece.d, piece.w, { degrees: piece.turn }));
const touching = (a, b) => a.g !== undefined && a.g === b.g;

/** The shapes of one icon, back to front: `{ role, tint, rings, piece }`; a filled hole is an `inlay`. */
export function bake(pieces) {
  const joint = new Map();
  const jointOf = (piece) => joint.get(piece) ?? joint.set(piece, covers(piece, GAP)).get(piece);
  const inFront = (piece, i) => pieces.slice(i + 1).filter((q) => q.kind !== 'H' && !q.flush && !touching(piece, q));
  const inlays = [];
  const shapes = [];
  pieces.forEach((piece, i) => {
    const joints = inFront(piece, i).map(jointOf);
    if (piece.kind === 'H') {
      if (piece.tint) inlays.push({ role: 'inlay', tint: piece.tint, rings: rings(subtract(grow(hole(piece), UNDERLAP), joints)) });
      return;
    }
    const holes = pieces.slice(i + 1).filter((q) => q.kind === 'H' && (!q.node || piece.role === 'n')).map(hole);
    shapes.push({ role: ROLE[piece.role], tint: piece.tint ?? 'slate', piece, rings: rings(subtract(covers(piece), [union([...joints, ...holes])])) });
  });
  return [...inlays, ...shapes];
}

let baked;
/** Every suite icon, sorted by name: `{ name, suite, shapes }`. */
export function render() {
  baked ??= Object.entries(DRAWINGS)
    .flatMap(([suite, icons]) => Object.entries(icons).map(([name, pieces]) => ({ name, suite, shapes: bake(pieces) })))
    .sort((a, b) => (a.name < b.name ? -1 : 1));
  return baked;
}

const path = (list) => list.map((ring) => `M${ring.map(([x, y]) => `${x} ${y}`).join('L')}z`).join('');

/** One icon as an SVG document. `ink` draws it whole in one colour. */
export function svg({ suite, shapes }, { finish = SUITES[suite].finish, dark = false, accent = SUITES[suite].accent[dark ? 1 : 0], ink = null } = {}) {
  const colour = ({ role, tint }) => {
    if (ink) return ink;
    if (finish === 'color') return tint === 'accent' ? accent : TINTS[tint][dark ? 1 : 0];
    return role === 'node' ? accent : (role === 'second' ? SECOND : INK)[dark ? 1 : 0];
  };
  const body = shapes
    .filter((s) => s.role !== 'inlay' || (finish === 'color' && !ink))
    .map((s) => `  <path fill="${colour(s)}" fill-rule="evenodd" d="${path(s.rings)}"/>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">\n${body.join('\n')}\n</svg>\n`;
}

/**
 * Writes to `out`: `<name>.svg` in its suite's finish, `dark/<name>.svg` the same for dark
 * interfaces, `mono/<name>.svg` in currentColor, and `index.json`. Returns how many icons.
 */
export function build(out) {
  for (const dir of ['dark', 'mono']) mkdirSync(join(out, dir), { recursive: true });
  const icons = render();
  for (const icon of icons) {
    writeFileSync(join(out, `${icon.name}.svg`), svg(icon));
    writeFileSync(join(out, 'dark', `${icon.name}.svg`), svg(icon, { dark: true }));
    writeFileSync(join(out, 'mono', `${icon.name}.svg`), svg(icon, { ink: 'currentColor' }));
  }
  writeFileSync(join(out, 'index.json'), `${JSON.stringify({ size: 24, suites: SUITES, icons: icons.map(({ name, suite }) => ({ name, suite })) }, null, 2)}\n`);
  return icons.length;
}
