// Writes the icons of Nodalix and of its default apps: one colour per app, filling the tile, and on
// it the app's object built from the same pieces and joints as every other icon.
//
//     node desktop/apps.mjs OUTPUT
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { H, L, P, ci, r4, rr } from '../suite/kit.mjs';
import { paint } from './color.mjs';

const CANVAS = 256;
const TILE = { at: 16, size: 224, radius: 51.5 };
/** Dark tiles get a lighter edge, so they still have a shape on a dark desktop. */
const EDGE = { '#263352': '#46567E', '#1F2740': '#414D73', '#39445F': '#5A688A' };
/** The side of the 24 grid on the tile. */
const ART = 158;

const p = (d, tint, options = {}) => P(d, 'b', { ...options, tint });
const on = (d, tint, options = {}) => P(d, 'b', { ...options, tint, flush: true });
const line = (d, tint, w, options = {}) => L(d, 'b', { ...options, tint, w });
const fill = (d, tint) => H(d, { solid: true, tint });
const draw = (d, tint, w) => H(d, { w, tint });

const teeth = Array.from({ length: 8 }, (_, i) => {
  const a = (i * Math.PI) / 4;
  const at = (r) => `${(12 + r * Math.cos(a)).toFixed(3)} ${(12 + r * Math.sin(a)).toFixed(3)}`;
  return `M${at(7)}L${at(9.2)}`;
}).join('');
// The mark of Nodalix, traced from its logo: the fold and the two pieces behind it.
const N = {
  front: 'M64 111.6V79C64 68 72.5 60 83.5 60C90.5 60 97 63 102.5 68.5L170 138C177 145 182 146.8 186 146.8C189 146.8 191.5 145.5 193 143.5V171C193 179.5 185.5 187 175 187C168.5 187 163 184.5 158.5 180L99 119.5C93 113 87.5 105.8 81.5 105.8C74 105.8 68 108 64 111.6Z',
  left: 'M64 111.6C68 108 74 105.8 81.5 105.8C87.5 105.8 93 113 99 119.5L103.6 124.2V178C103.6 184.5 97.5 187.5 91.5 185C88.5 183.8 85 181.5 82 179.3L71 171C66.5 167.6 64 162.4 64 156.8Z',
  right: 'M153 120.5V73C153 66.8 159.5 64.6 165 67C167 68 168.5 69 170 70L183.5 80C189.5 84.5 193 91.5 193 99V143.5C191.5 145.5 189 146.8 186 146.8C182 146.8 177 145 170 138Z',
};
const mark = (d) => d.replace(/(-?[\d.]+) (-?[\d.]+)/g, (_, x, y) => `${((x - 128.5) * 0.157 + 12).toFixed(3)} ${((y - 125) * 0.157 + 12).toFixed(3)}`)
  .replace(/V(-?[\d.]+)/g, (_, y) => `V${((y - 125) * 0.157 + 12).toFixed(3)}`);

const keys = [0, 1, 2].flatMap((row) => [0, 1, 2].map((column) => [7.9 + column * 4.1, 10.6 + row * 3.7, row === 2 && column === 2]));
const days = [0, 1, 2].flatMap((row) => [0, 1, 2, 3].map((column) => [6.6 + column * 3.6, 12 + row * 3.1])).filter((_, i) => i !== 6);

export const APPS = {
  'nodalix-logo': ['#0B57E3', p(mark(N.left), 'ice'), p(mark(N.right), 'cyan'), p(mark(N.front), 'white')],
  'os.nodalix.Archivador': ['#17A3BA',
    p('M4.5 3.25h4.1c.8 0 1.55.35 2.05.95l.9 1.1c.3.35.7.55 1.15.55H19.5a3 3 0 0 1 3 3V12h-21V6.25a3 3 0 0 1 3-3z', 'foam'),
    p(r4(1.5, 8.6, 21, 12.4, 2.2, 2.2, 3.2, 3.2), 'white'), H('M9.25 12.6h5.5', { w: 1.9 })],
  'os.nodalix.Settings': ['#5A6784', line(teeth, 'white', 4, { g: 'gear' }), p(ci(12, 12, 7.6), 'white', { g: 'gear' }), H(ci(12, 12, 4.4), { solid: true }), on(ci(12, 12, 2.6), 'aqua')],
  'os.nodalix.Monitor': ['#263352', p(rr(1.5, 3, 21, 15, 3.2), 'white'), H('M4.75 11h3.1l1.9-4 3.6 7.6 2.1-3.6h3.8', { w: 1.9, tint: 'green' }), p(rr(7.5, 19.6, 9, 2.4, 1.2), 'mist')],
  'os.nodalix.Store': ['#7450E6', line('M8 8V6.6a4 4 0 0 1 8 0V8', 'lilac', 2.2), p('M5.5 8.25h13a1.6 1.6 0 0 1 1.6 1.45l.95 9.4a3 3 0 0 1-3 3.3H5.95a3 3 0 0 1-3-3.3l.95-9.4a1.6 1.6 0 0 1 1.6-1.45z', 'white'), draw('M8.500 12.25a3.500 3.5 0 0 0 7 0', 'amber', 2)],
  'os.nodalix.Terminal': ['#1F2740', line('M4.500 6.5L10 12l-5.5 5.5', 'aqua', 3.4), line('M12.750 18h7', 'white', 3.4)],
  'os.nodalix.Vista': ['#E2508F', p(rr(1.75, 3.25, 17, 15, 3), 'white'), fill('M4.400 14.7l3.600-4.7c.5-.6 1.3-.6 1.8 0l4.700 5.7H5c-.8 0-1.1-.4-.6-1z', 'pink'), fill(ci(14.2, 7.4, 1.6), 'amber'), line('M19.500 19.5l2 2', 'blush', 2.8, { g: 'loupe' }), p(ci(16.5, 16.5, 4.5), 'blush', { g: 'loupe' }), fill(ci(16.5, 16.5, 2.5), 'white')],
  'os.nodalix.Calculator': ['#39445F', p(rr(3.75, 1.5, 16.5, 21, 3.2), 'white'), fill(rr(5.9, 3.75, 12.2, 4, 1.2), 'night'), ...keys.map(([x, y, last]) => fill(rr(x - 1.45, y - 1.2, 2.9, 2.7, 0.85), last ? 'amber' : 'steel'))],
  'os.nodalix.Editor': ['#A43BB5', p('M6.500 1.5h6.750a1 1 0 0 1 1 1v3.750a3 3 0 0 0 3 3h2.250a1 1 0 0 1 1 1V19.500a3 3 0 0 1-3 3H6.500a3 3 0 0 1-3-3v-15a3 3 0 0 1 3-3z', 'white'), p('M15.750 2.6c0-.9 1.05-1.35 1.7-.7l2.850 3.2c.6.65.150 1.7-.75 1.7H17.250a1.500 1.5 0 0 1-1.5-1.5z', 'orchid'), draw('M7.250 12h3.500', 'plum', 1.9), draw('M7.250 15.25h9.250', 'mist', 1.9), draw('M7.250 18.5h6', 'mist', 1.9)],
  'os.nodalix.Screenshot': ['#4B5EE4', p('M8.900 3.25h6.200a1.500 1.5 0 0 1 1.5 1.5V7h-9.2V4.750a1.500 1.5 0 0 1 1.5-1.5z', 'peri', { g: 'camera' }), p(rr(1.5, 5.9, 21, 14.85, 3.4), 'white', { g: 'camera' }), fill(ci(12, 13.3, 5), 'indigo'), on(ci(12, 13.3, 2.7), 'aqua'), fill(ci(19, 9.25, 1.1), 'coral')],
  'os.nodalix.Calendar': ['#3B7BEB', p(r4(2, 3.5, 20, 5, 3, 3, .8, .8), 'coral'), line('M7.250 2.25v2.250M16.750 2.25v2.250', 'white', 2.2), p(r4(2, 10, 20, 12, .8, .8, 3, 3), 'white'), ...days.map(([x, y]) => fill(rr(x - .95, y - .05, 1.9, 1.9, .6), 'mist')), fill(rr(12.45, 14.45, 3.2, 3.2, 1), 'coral')],
  'os.nodalix.Maps': ['#1E9E62', p('M2 6.25c0-.7.4-1.3 1.05-1.55L7.750 3v15.250L3.600 19.9c-.8.3-1.6-.25-1.6-1.1z', 'white'), p('M9.250 3l5.500 2v15.250l-5.5-2z', 'mint'), p('M16.250 5l4.150-1.65c.8-.3 1.6.250 1.6 1.1V17c0 .7-.4 1.3-1.05 1.55l-4.7 1.7z', 'white'), p('M16 5.75a4.250 4.25 0 0 1 4.25 4.25c0 2.6-2.4 4.9-3.6 6a.95.95 0 0 1-1.3 0c-1.2-1.1-3.6-3.4-3.6-6A4.250 4.25 0 0 1 16 5.75z', 'coral'), fill(ci(16, 10, 1.5), 'white')],
  'os.nodalix.Notes': ['#F3A51E', p(r4(3.5, 3, 17, 5, 3, 3, .8, .8), 'brown'), p(r4(3.5, 9.5, 17, 13, .8, .8, 3, 3), 'white'), draw('M7 13.25h10M7 16.25h10', 'mist', 1.8), draw('M7 19.25h4.500', 'amber', 1.8), line('M8 1.75v2.500M16 1.75v2.500', 'white', 2)],
  'os.nodalix.Reminders': ['#6C9F26', ...[4.75, 12, 19.25].flatMap((y, i) => [p(ci(4.75, y, 2.75), i < 2 ? 'white' : 'lime'), p(rr(9.5, y - 1.5, 12.5, 3, 1.5), i < 2 ? 'white' : 'lime')]), draw('M3.600 4.85l.850.85 1.5-1.7M3.600 12.1l.850.85 1.5-1.7', 'leaf', 1.1)],
  'os.nodalix.Weather': ['#3A9DF0', p(ci(15.75, 8, 5.5), 'amber'), p('M7 20.5a5 5 0 0 1-.7-9.95 6.25 6.25 0 0 1 12 1.7A4.200 4.2 0 0 1 17.75 20.5z', 'white')],
  'nodalix-phone-link': ['#0F9C86', p(rr(3, 1.25, 12.5, 21.5, 3.2), 'white'), fill(rr(4.9, 3.15, 8.7, 17.7, 1.5), 'foamy'), on(rr(7.6, 4.5, 3.3, 1.25, .62), 'white'), p(rr(9, 9.25, 13.5, 8.5, 2.8), 'white'), draw('M12.500 13.5h6M16.400 11.4l2.100 2.1-2.1 2.1', 'jade', 1.8)],
  'dev.danielmiguelt.Brujula': ['#F07A22', p(ci(12, 12, 10.5), 'white'), draw('M12 4.2v.9M12 18.9v.9M4.200 12h.9M18.900 12h.9', 'mist', 1.5), fill('M16.900 7.1L13.800 13.8 10.2 10.2z', 'coral'), fill('M7.100 16.9L10.200 10.2 13.8 13.8z', 'night')],
  'dev.danielmiguelt.Buzon': ['#E0403F', p('M2 9.6c0-.7.75-1.1 1.3-.75l7.300 4.7c.85.55 1.95.55 2.8 0l7.300-4.7c.55-.35 1.3.05 1.3.75V17.500a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3z', 'white'), p('M5 3.5h14a3 3 0 0 1 2.7 1.7c.250.55.05 1.15-.45 1.5L12.850 12c-.5.35-1.2.350-1.7 0L2.750 6.7c-.5-.35-.7-.95-.45-1.5A3 3 0 0 1 5 3.5z', 'blush')],
};

const TONES = {
  white: '#FFFFFF', ice: '#9CC4FF', cyan: '#35D3E4', foam: '#A9E7F0', aqua: '#35D3E4', mist: '#BCC6D8', steel: '#93A0BA', night: '#2A3450', green: '#17B981',
  lilac: '#CDBEFF', amber: '#FFB72E', pink: '#E2508F', blush: '#FFC4CB', orchid: '#EBB6F3', plum: '#A43BB5', peri: '#B7C1FF', indigo: '#28337F', coral: '#F2564D',
  mint: '#A5E3C4', brown: '#6A3F05', lime: '#C9E39A', leaf: '#5C8A1C', foamy: '#54C6B4', jade: '#0F9C86',
};

/** One app's icon: a full tile, and the art in the middle of it. */
export function app(name) {
  const [tile, ...pieces] = APPS[name];
  const { at, size, radius } = TILE;
  const offset = (CANVAS - ART) / 2;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${CANVAS}" height="${CANVAS}" viewBox="0 0 ${CANVAS} ${CANVAS}"><!-- Nodalix icon, drawn by packages/icons/desktop in getnodalia/nodalia-design -->`
    + `<rect x="${at}" y="${at + 4}" width="${size}" height="${size}" rx="${radius}" fill="#0B1020" fill-opacity=".14"/><rect x="${at}" y="${at}" width="${size}" height="${size}" rx="${radius}" fill="${tile}"/>`
    + (EDGE[tile] ? `<rect x="${at + 1.5}" y="${at + 1.5}" width="${size - 3}" height="${size - 3}" rx="${radius - 1.5}" fill="none" stroke="${EDGE[tile]}" stroke-width="3"/>` : '')
    + `<g transform="translate(${offset} ${offset})">${paint(pieces, TONES, ART)}</g></svg>\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = process.argv[2];
  if (!out) throw new Error('usage: node desktop/apps.mjs OUTPUT');
  mkdirSync(out, { recursive: true });
  for (const name of Object.keys(APPS)) writeFileSync(join(out, `${name}.svg`), app(name));
  console.log(`${Object.keys(APPS).length} files`);
}
