// Turns the drafting drawings into parts (`render`) and SVG files (`svg`).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { BLOCKS } from './blocks.mjs';
import { ENGINEERING } from './engineering.mjs';
import { DRAWINGS } from './icons.mjs';
import { ROLES, kit } from './kit.mjs';
import { SKETCH } from './sketch.mjs';

const draw = (drawing, small) => {
  const k = kit(small);
  drawing(k);
  return k.parts.filter((p) => p.fill || (p.stroke && p.width > 0));
};

/** Every drafting icon, sorted by name: `{ name, group, parts, small }`. */
export const render = () =>
  Object.entries({ ...DRAWINGS, ...ENGINEERING, ...SKETCH, ...BLOCKS })
    .map(([name, [group, drawing]]) => ({ name, group, parts: draw(drawing, false), small: draw(drawing, true) }))
    .sort((a, b) => (a.name < b.name ? -1 : 1));

/** An icon's parts as an SVG in NDL's display colours. */
export function svg(parts, { dark = false, roles = ROLES } = {}) {
  const colour = (role) => (role ? roles[role][dark ? 1 : 0] : 'none');
  const body = parts.map(({ d, fill, stroke, width, dash }) =>
    `  <path d="${d}" fill="${colour(fill)}" fill-rule="evenodd"${stroke ? ` stroke="${colour(stroke)}" stroke-width="${width}" stroke-linejoin="round" stroke-linecap="${dash ? 'butt' : 'round'}"` : ''}${dash ? ` stroke-dasharray="${dash.join(' ')}"` : ''}/>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">\n${body.join('\n')}\n</svg>\n`;
}

/** Writes every icon to `<out>/<name>.svg` and `<out>/dark/<name>.svg`; returns how many. */
export function build(out) {
  mkdirSync(join(out, 'dark'), { recursive: true });
  const icons = render();
  for (const { name, parts } of icons) {
    writeFileSync(join(out, `${name}.svg`), svg(parts));
    writeFileSync(join(out, 'dark', `${name}.svg`), svg(parts, { dark: true }));
  }
  return icons.length;
}
