// Writes the desktop's icons as a freedesktop icon theme's `symbolic` folder: 16 px files in one ink
// the desktop recolours itself. `dim` pieces keep a third of it, and a `state` piece takes the
// desktop's own error, warning or success colour. Names whose drawing has a direction get a
// mirrored `-rtl` twin, which GTK picks when the language reads from right to left.
//
//     node desktop/build.mjs OUTPUT
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import clipping from 'polygon-clipping';
import { bake } from '../suite/build.mjs';
import { DESKTOP } from './names.mjs';

/** Names that point somewhere, so they turn round in a right-to-left language. */
const DIRECTED = `application-exit audio-speakers audio-volume-high audio-volume-low audio-volume-medium audio-volume-muted
audio-volume-overamplified document-revert edit-clear edit-redo edit-undo format-indent-less format-indent-more go-first
go-jump go-last go-next go-previous mail-forward mail-replied mail-reply-all mail-reply-sender media-seek-backward
media-seek-forward media-skip-backward media-skip-forward network-cellular-acquiring network-cellular-disabled
network-cellular-hardware-disabled network-cellular-no-route network-cellular-offline network-cellular-signal-excellent
network-cellular-signal-good network-cellular-signal-none network-cellular-signal-ok network-cellular-signal-weak pan-end
pan-start security-medium selection-end selection-start semi-starred sidebar-show sidebar-show-right system-log-out
system-switch-user view-list-bullet view-list-ordered view-sort-ascending view-sort-descending view-wrapped`.split(/\s+/);

const SIZE = 16;
const round = (v) => Math.round(((v * SIZE) / 24) * 1000) / 1000;

/** Faint pieces that touch become one shape, so nothing shows twice where they overlap. */
function merged(shapes) {
  const faint = shapes.filter(({ piece }) => piece.dim && !piece.state);
  if (faint.length < 2) return shapes;
  const whole = clipping.union(...faint.map(({ rings }) => clipping.xor(...rings.map((ring) => [ring]))));
  return [{ ...faint[0], rings: whole.flat().map((ring) => ring.slice(0, -1)) }, ...shapes.filter((shape) => !faint.includes(shape))];
}

/** One icon as a symbolic SVG. `mirrored` turns it left to right. */
export function symbolic(pieces, mirrored = false) {
  const turned = pieces.some((piece) => piece.flip) !== mirrored;
  const at = ([x, y]) => `${round(turned ? 24 - x : x)} ${round(y)}`;
  const body = merged(bake(pieces).filter(({ role, rings }) => role !== 'inlay' && rings.length))
    .map(({ piece, rings }) => {
      const state = piece.state ? ` class="${piece.state}"` : '';
      const faint = piece.dim ? ' fill-opacity="0.35"' : '';
      return `<path${state} fill="#1d212d"${faint} fill-rule="evenodd" d="${rings.map((ring) => `M${ring.map(at).join('L')}z`).join('')}"/>`;
    });
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE}" height="${SIZE}" viewBox="0 0 ${SIZE} ${SIZE}">${body.join('')}</svg>\n`;
}

/** Every file of the theme: `[path, content]`. */
export function files() {
  return Object.entries(DESKTOP).flatMap(([group, icons]) =>
    Object.entries(icons).flatMap(([name, pieces]) => [
      [`${group}/${name}-symbolic.svg`, symbolic(pieces)],
      ...(DIRECTED.includes(name) ? [[`${group}/${name}-symbolic-rtl.svg`, symbolic(pieces, true)]] : []),
    ]),
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = process.argv[2];
  if (!out) throw new Error('usage: node desktop/build.mjs OUTPUT');
  const all = files();
  for (const [path, content] of all) {
    mkdirSync(join(out, path, '..'), { recursive: true });
    writeFileSync(join(out, path), content);
  }
  console.log(`${all.length} files`);
}
