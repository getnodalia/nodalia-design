// Writes the desktop's full-colour icons: folders, files, devices and places, as a freedesktop icon
// theme's `scalable` folder. Same pieces and joints as the symbolic ones, but every piece has the
// colour of what it is, in mid tones that hold on a light wallpaper and on a dark one, and a mark
// that is cut out of a piece shows white or ink instead of what is behind.
//
//     node desktop/color.mjs OUTPUT
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { bake } from '../suite/build.mjs';
import { H, L, P, ci, r4, rp, rr } from '../suite/kit.mjs';

const SIZE = 64;
const TONES = {
  aqua: '#2FC3D6', lagoon: '#1590A8', ink: '#232A3D', white: '#FFFFFF', paper: '#E6EBF3', mist: '#C3CCDB', steel: '#929EB6', slate: '#6B7894',
  blue: '#3B7BEB', sky: '#9CC2FA', green: '#1FA468', mint: '#8FDDB6', orange: '#EE7434', peach: '#FBC19C', violet: '#7856E2', lilac: '#C3B2F8',
  pink: '#E2508F', rose: '#F7B1CE', amber: '#F2A422', cream: '#FBD78F', red: '#E5484D', coral: '#F0605A', blush: '#F6ABAB', graphite: '#55617C', night: '#3F4A67',
};

const tint = (pieces, body, node = body) => pieces.map((p) => (p.tint || p.kind === 'H' ? p : { ...p, tint: p.role === 'n' ? node : body }));
/** Marks filled in one tone. */
const marks = (tone, ...pieces) => pieces.map((p) => ({ ...p, tint: tone, node: false }));

// Folders ------------------------------------------------------------------------------------
const BACK = P('M4.5 3.25h4.1c.8 0 1.55.35 2.05.95l.9 1.1c.3.35.7.55 1.15.55H19.5a3 3 0 0 1 3 3V12h-21V6.25a3 3 0 0 1 3-3z', 'b', { tint: 'lagoon' });
const FRONT = P(r4(1.5, 8.6, 21, 12.4, 2.2, 2.2, 3.2, 3.2), 'b', { tint: 'aqua' });
const folder = (...glyph) => [BACK, FRONT, ...marks('white', ...glyph)];
const open = [BACK, P('M6.1 10.4h15.1c1.4 0 2.35 1.35 1.9 2.65l-2.1 6.2A2.6 2.6 0 0 1 18.55 21H3.6c-1.4 0-2.4-1.4-1.95-2.7l2-6.1a2.6 2.6 0 0 1 2.45-1.8z', 'b', { tint: 'aqua' })];
const w = 1.6;
const places = {
  folder: folder(),
  'folder-documents': folder(H('M8.25 12.6h7.5M8.25 14.9h7.5M8.25 17.2h4.5', { w: 1.3 })),
  'folder-download': folder(H('M12 11.6v5.8M9.3 14.9l2.700 2.7 2.7-2.7', { w })),
  'folder-music': folder(H('M10.6 16.8v-4.3l4.600-1v4.200', { w: 1.3 }), H(ci(9.5, 16.8, 1.7) + ci(14.1, 15.7, 1.7), { solid: true })),
  'folder-pictures': folder(H('M7 17.9l3.400-4.3c.3-.4.9-.4 1.2 0l2 2.5 1.1-1.2c.3-.35.85-.35 1.15 0l2.150 2.6c.4.5.05 1.2-.6 1.2H7.600c-.65 0-1-.75-.6-1.25z', { solid: true }), H(ci(15.5, 12.4, 1.2), { solid: true })),
  'folder-projects': folder(H('M9.6 12.3l-2.5 2.5 2.5 2.5M14.4 12.3l2.5 2.5-2.5 2.5', { w })),
  'folder-publicshare': folder(H(ci(12, 12.9, 1.75) + 'M8.500 18.1c0-1.9 1.55-3 3.5-3s3.500 1.1 3.5 3a.5.5 0 0 1-.5.5H9a.5.5 0 0 1-.5-.5z', { solid: true })),
  'folder-remote': folder(H('M9.2 18a2.500 2.5 0 0 1-.25-5 3.7 3.7 0 0 1 7.1.5A2.300 2.3 0 0 1 15.7 18z', { solid: true })),
  'folder-templates': folder(H('M8 12.3h8v5.400H8zM11.500 12.3v5.400M11.500 14.9H16', { w: 1.3 })),
  'folder-videos': folder(H(rp([[9.9, 11.7, .8], [15.7, 14.85, .8], [9.9, 18, .8]]), { solid: true })),
  'folder-drag-accept': open,
  'user-home': folder(H('M12 11.3l3.800 3.05c.2.15.3.4.3.65V17.500a.8.8 0 0 1-.8.8H8.700a.8.8 0 0 1-.8-.8V15c0-.25.100-.5.3-.65z', { solid: true })),
  'user-bookmarks': folder(H('M9.300 11.7h5.400a.5.5 0 0 1 .5.5v5.700c0 .45-.5.7-.85.4L12 16.5l-2.35 1.8c-.35.3-.85.050-.85-.4v-5.7a.5.5 0 0 1 .5-.5z', { solid: true })),
  'user-desktop': folder(H(rr(7.6, 11.9, 8.8, 5, 1.1) + 'M10.25 18.9h3.5', { w: 1.4 })),
  'user-trash': tint(trash(false), 'steel', 'aqua'),
  'network-server': rack('aqua'),
  'network-workgroup': [L('M12 9v4.5M5.500 17v-1.5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2V17', 'b', { w: 2, g: 'net', tint: 'steel' }), P(rr(7.5, 2, 9, 7.5, 2), 'n', { tint: 'aqua' }), P(rr(1.75, 15.5, 7.5, 6.5, 1.9), 'b', { tint: 'slate' }), P(rr(14.75, 15.5, 7.5, 6.5, 1.9), 'b', { tint: 'slate' })],
};

function trash(full) {
  return [
    ...(full ? [P(rp([[6.5, 8, .8], [8.5, 2.75, .8], [13, 4.2, .8], [12, 9, .8]]), 'b', { tint: 'sky', g: 'full' }), P(rp([[11, 8.5, .8], [13.5, 3.75, .8], [17.8, 5.9, .8], [16.5, 9, .8]]), 'n', { tint: 'amber', g: 'full' })] : []),
    P('M4.900 9.75h14.200l-1 9.6a3 3 0 0 1-3 2.65H8.900a3 3 0 0 1-3-2.65z', 'b'),
    ...(full ? [] : [L('M9.5 5V3.6a1.4 1.4 0 0 1 1.4-1.4h2.2a1.4 1.4 0 0 1 1.4 1.4V5', 'b', { w: 1.7, tint: 'aqua', g: 'lid' }), P(rr(3, 4.25, 18, 3.9, 1.9), 'n', { tint: 'aqua', g: 'lid' })]),
    H('M9.600 13l.350 5.5M14.400 13l-.35 5.5', { w: 1.5, tint: 'white' }),
  ];
}
function rack(light) {
  const unit = (y) => [P(rr(2.5, y, 19, 5.6, 1.9), 'b', { tint: 'slate' })];
  return [...unit(2.2), ...unit(9.2), ...unit(16.2), H(ci(17.7, 5, 1.05) + ci(17.7, 12, 1.05) + ci(17.7, 19, 1.05), { solid: true, tint: light }), H('M6 5h5M6 12h5M6 19h5', { w: 1.3, tint: 'mist' })];
}

// Files --------------------------------------------------------------------------------------
const SHEET = 'M6.500 1.5h6a1 1 0 0 1 1 1v3.750a3 3 0 0 0 3 3h3.250a1 1 0 0 1 1 1V19.500a3 3 0 0 1-3 3H6.500a3 3 0 0 1-3-3v-15a3 3 0 0 1 3-3z';
const FOLD = 'M15 2.6c0-.9 1.05-1.35 1.7-.7l3.600 3.95c.6.65.150 1.7-.75 1.7H16.500a1.500 1.5 0 0 1-1.5-1.5z';
/** A sheet in the colour of its kind, a lighter fold and a white mark. */
const file = (tone, fold, ...glyph) => [P(SHEET, 'b', { tint: tone }), P(FOLD, 'n', { tint: fold }), ...marks('white', ...glyph)];
/** The same for a template: pale, with its mark in colour. */
const template = (tone, fold, ...glyph) => [P(SHEET, 'b', { tint: fold }), P(FOLD, 'n', { tint: tone }), ...marks(tone, ...glyph)];
const LINES = H('M7.500 13h9M7.500 15.9h9M7.500 18.8h5.500', { w: 1.5 });
const GRID = H('M7.250 12.5h9.500v6.700h-9.5zM7.250 15.85h9.500M11 12.5v6.700', { w: 1.35 });
const SLIDE = H('M7 12.25h10v5.500H7zM12 17.75v2', { w: 1.4 });
const PICTURE = [H('M6.750 18.2l3-3.9c.4-.5 1.05-.5 1.45 0l1.900 2.4 1-1.15c.4-.45 1.05-.45 1.45 0l1.750 2.2c.550.7.05 1.65-.8 1.65H7.500c-.9 0-1.3-.6-.75-1.2z', { solid: true }), H(ci(15.4, 12.6, 1.3), { solid: true })];
const PLAY = H(rp([[9.25, 11.5, .9], [16, 15.5, .9], [9.25, 19.5, .9]]), { solid: true });
const NOTE = [H('M10.300 18.25v-5.5l5.200-1.15v5.300', { w: 1.45 }), H(ci(8.95, 18.25, 1.95) + ci(14.15, 16.9, 1.95), { solid: true })];
const CODE = H('M9.400 12.5l-2.9 3 2.9 3M14.600 12.5l2.900 3-2.9 3', { w: 1.7 });
const COG = H(ci(12, 15.5, 2.6) + 'M12 11.4v1.500M12 18.1v1.500M7.900 15.5h1.500M14.600 15.5h1.500M9.100 12.6l1.050 1.05M13.850 17.35l1.050 1.05M14.900 12.6l-1.05 1.05M10.150 17.35L9.100 18.4', { w: 1.45 });
const SOLID = file('lagoon', 'aqua', H('M12 11.25l4 2.2v4.300l-4 2.2-4-2.2v-4.3zM8 13.45l4 2.2 4-2.2M12 15.65v4.300', { w: 1.3 }));
const mimetypes = {
  'text-x-generic': file('steel', 'mist', LINES),
  'text-x-preview': file('steel', 'mist', H(ci(11.25, 14.75, 2.9), { w: 1.6 }), H('M13.500 17l2.250 2.25', { w: 1.8 })),
  'text-html': file('orange', 'peach', H(ci(12, 15.5, 4) + 'M8 15.5h8M12 11.5c-2.3 2.3-2.3 5.7 0 8M12 11.5c2.300 2.3 2.3 5.7 0 8', { w: 1.2 })),
  'text-x-script': file('night', 'aqua', H('M7.500 12.5l3 3-3 3M12.500 18.5h4', { w: 1.7 })),
  'image-x-generic': file('green', 'mint', ...PICTURE),
  'audio-x-generic': file('pink', 'rose', ...NOTE),
  'video-x-generic': file('violet', 'lilac', PLAY),
  'font-x-generic': file('graphite', 'mist', H('M8.250 19.25l3.750-7.5 3.75 7.5M9.700 16.9h4.600', { w: 1.6 })),
  'application-certificate': file('amber', 'cream', H(ci(12, 14, 2.75), { w: 1.6 }), H('M10.300 16.5v3.250l1.700-1 1.7 1V16.500', { w: 1.4 })),
  'application-x-addon': file('green', 'mint', H('M8.500 12.9h1.900a1.600 1.6 0 1 1 3.2 0h1.900v2a1.600 1.6 0 1 1 0 3.1v1.700h-7z', { solid: true })),
  'application-x-executable': file('slate', 'aqua', COG),
  'application-x-sharedlib': file('steel', 'mist', COG),
  'application-x-firmware': file('graphite', 'mist', H(rr(8.75, 12.25, 6.5, 6.5, 1.2) + 'M10.500 10.9v1M13.500 10.9v1M10.500 19v1.100M13.500 19v1.100M7.400 14h1M7.400 17h1M15.600 14h1M15.600 17h1', { w: 1.3 })),
  'application-x-generic': file('mist', 'steel', H('M8.200 15.5h.01M12 15.5h.01M15.800 15.5h.01', { w: 2.2 })),
  model: SOLID, 'model-x-generic': SOLID,
  // The shared types call a solid an image where they give no icon of their own.
  ...Object.fromEntries(['stl', 'obj', 'mtl', '3mf', 'step', 'iges', 'gltf-binary', 'gltf+json', 'vrml'].map((type) => [`model-${type}`, SOLID])),
  'application-pdf': file('red', 'blush', H(rr(7, 12, 4, 3.6, .8), { solid: true }), H('M13.5 12.75h3M13.5 15h3M7.75 18.6h8.75', { w: 1.5 })),
  'x-office-calendar': file('coral', 'blush', H(rr(7.4, 12.4, 9.2, 7, 1.2), { w: 1.4 }), H('M7.4 14.6h9.2M10 11.1v1.6M14 11.1v1.6', { w: 1.4 })),
  'x-office-document': file('blue', 'sky', LINES), 'x-office-document-template': template('blue', 'sky', LINES),
  'x-office-spreadsheet': file('green', 'mint', GRID), 'x-office-spreadsheet-template': template('green', 'mint', GRID),
  'x-office-presentation': file('orange', 'peach', SLIDE), 'x-office-presentation-template': template('orange', 'peach', SLIDE),
  'x-office-drawing': file('amber', 'cream', H('M7.500 18.75c.2-3 2.3-1.5 3.2-3.5s1.300-4 5.8-3.5', { w: 1.6 }), H(ci(7.7, 18.5, 1.5) + ci(16.3, 11.75, 1.5), { solid: true })),
  'x-office-addressbook': [P(rr(3.5, 1.75, 17, 20.5, 3.2), 'b', { tint: 'blue' }), P(rr(1.25, 5.5, 3.5, 3, 1.3) + rr(1.25, 10.5, 3.5, 3, 1.3) + rr(1.25, 15.5, 3.5, 3, 1.3), 'n', { tint: 'sky' }), ...marks('white', H(ci(12.75, 9.25, 2.6) + 'M8 17.25c0-2.6 2.1-4.2 4.75-4.2s4.750 1.6 4.75 4.2a.75.75 0 0 1-.75.75h-8a.75.75 0 0 1-.75-.75z', { solid: true }))],
  'package-x-generic': box('amber', 'cream'),
  'x-package-repository': box('lagoon', 'aqua'),
  'inode-directory': folder(),
  'inode-symlink': file('steel', 'aqua', H('M8 18.5v-1.5a3 3 0 0 1 3-3h4.500M13.250 11.5l2.500 2.5-2.5 2.5', { w: 1.7 })),
};
function box(tone, light) {
  return [P(r4(2, 2.75, 20, 5.5, 2.4, 2.4, 1.2, 1.2), 'n', { tint: light }), P(r4(3, 9.75, 18, 11.75, .8, .8, 3.2, 3.2), 'b', { tint: tone }), H('M9.250 13.25h5.500', { w: 1.9, tint: 'white' })];
}

// Devices ------------------------------------------------------------------------------------
const SCREEN = [P(rr(1.5, 3, 21, 14.5, 3), 'b', { tint: 'slate' }), H(rr(3.4, 4.9, 17.2, 10.7, 1.4), { solid: true, tint: 'aqua' })];
const drive = (...detail) => [P('M6.300 3.25h11.400a2.500 2.5 0 0 1 2.35 1.65l2.200 6.35H1.750l2.200-6.35A2.500 2.5 0 0 1 6.3 3.25z', 'b', { tint: 'mist' }), P(r4(1.5, 11.9, 21, 8.85, 1.5, 1.5, 3, 3), 'b', { tint: 'slate' }), ...detail];
const LAMP = H(ci(18.25, 16.3, 1.25), { solid: true, tint: 'aqua' });
const printer = [P(r4(6.25, 1.75, 11.5, 6, 2, 2, .5, .5), 'b', { tint: 'mist' }), P(rr(1.75, 7.25, 20.5, 10.5, 3), 'b', { tint: 'slate' }), P(r4(6, 13.25, 12, 9, 1, 1, 2, 2), 'n', { tint: 'aqua' }), H('M9 16.75h6M9 19.25h3.500', { w: 1.3, tint: 'white' }), H(ci(18.4, 9.7, 1.05), { solid: true, tint: 'aqua' })];
const disc = [P(ci(12, 12, 10.25), 'b', { tint: 'mist' }), P('M12 12L20.700 6.7A10.250 10.25 0 0 1 20.7 17.3z', 'n', { tint: 'aqua', flush: true }), H(ci(12, 12, 3.7), { solid: true, tint: 'slate' }), P(ci(12, 12, 1.5), 'n', { tint: 'white', flush: true })];
const phones = [L('M4 15V12a8 8 0 0 1 16 0v3', 'b', { w: 2.6, tint: 'slate' }), P(rr(1.9, 12.75, 5.6, 8.25, 2.5), 'n', { tint: 'aqua' }), P(rr(16.5, 12.75, 5.6, 8.25, 2.5), 'n', { tint: 'aqua' })];
const devices = {
  computer: [...SCREEN, P(rr(7.5, 19.2, 9, 2.4, 1.2), 'b', { tint: 'steel' })],
  'video-display': [...SCREEN, P(rr(7.5, 19.2, 9, 2.4, 1.2), 'b', { tint: 'steel' })],
  'audio-headphones': phones,
  'audio-headset': [...phones.slice(0, 1), P(rr(10.25, 19.6, 4.9, 3, 1.5), 'b', { tint: 'steel' }), ...phones.slice(1)],
  'camera-web': [P(rr(6.5, 19.5, 11, 2.7, 1.35), 'b', { tint: 'steel' }), P(ci(12, 10, 8.25), 'b', { tint: 'slate' }), H(ci(12, 10, 5), { solid: true, tint: 'ink' }), P(ci(12, 10, 3), 'n', { tint: 'aqua', flush: true }), P(ci(13.2, 8.7, .85), 'n', { tint: 'white', flush: true })],
  'drive-harddisk': drive(LAMP, H('M5.250 16.3h5.500', { w: 1.5, tint: 'mist' })),
  'drive-multidisk': rack('aqua'),
  'drive-optical': drive(H('M5.250 15h13.500', { w: 1.5, tint: 'ink' }), H(ci(18.25, 18.1, .95), { solid: true, tint: 'aqua' })),
  'drive-removable-media': drive(LAMP, H('M7.200 16.3h.01M10.200 16.3h.01M4.900 16.3h.01', { w: 1.7, tint: 'mist' })),
  'ebook-reader': [P(rr(3.75, 1.5, 16.5, 21, 3), 'b', { tint: 'slate' }), H(rr(5.9, 3.7, 12.2, 14.3, 1.2), { solid: true, tint: 'paper' }), L('M8.250 7.25h7.500M8.250 10.25h7.500M8.250 13.25h4.500', 'b', { w: 1.3, tint: 'steel', flush: true }), H('M10.750 20.25h2.500', { w: 1.3, tint: 'aqua' })],
  'input-gaming': [P('M7.250 5.5h9.500a5.500 5.5 0 0 1 5.4 4.5l1 5.7a3.150 3.15 0 0 1-5.5 2.6l-1.55-1.8H7.900l-1.55 1.8a3.150 3.15 0 0 1-5.5-2.6l1-5.7a5.500 5.5 0 0 1 5.4-4.5z', 'b', { tint: 'slate' }), H('M7.800 9v4M5.800 11h4', { w: 1.7, tint: 'white' }), H(ci(15.25, 12.25, 1.2) + ci(17.9, 9.8, 1.2), { solid: true, tint: 'aqua' })],
  'input-keyboard': [P(rr(1.25, 5.25, 21.5, 13.5, 3), 'b', { tint: 'slate' }), H('M5.250 9.25h.01M8.600 9.25h.01M12 9.25h.01M15.400 9.25h.01M18.750 9.25h.01M5.250 12.25h.01M8.600 12.25h.01M12 12.25h.01M15.400 12.25h.01M18.750 12.25h.01', { w: 1.9, tint: 'white' }), H('M8.500 15.4h7', { w: 1.9, tint: 'aqua' })],
  'input-mouse': [P(rr(5, 1.5, 14, 21, 7), 'b', { tint: 'slate' }), H('M12 5.5v4', { w: 2.2, tint: 'aqua' })],
  'input-tablet': [P(rr(1.5, 6.25, 21, 15, 3), 'b', { tint: 'slate' }), H(rr(3.9, 8.6, 16.2, 10.3, 1.2), { solid: true, tint: 'mist' }), L('M20.300 2.6L11.500 14.2', 'n', { w: 3, tint: 'aqua' })],
  'media-flash': [P('M5.750 1.75h8.400c.8 0 1.55.3 2.1.900l3.350 3.35c.550.55.900 1.3.900 2.1V19.250a3 3 0 0 1-3 3H5.750a3 3 0 0 1-3-3V4.750a3 3 0 0 1 3-3z', 'b', { tint: 'slate' }), H('M7 4.9v3M10.250 4.9v3M13.500 4.9v3', { w: 1.7, tint: 'amber' }), P(rr(5.5, 12.5, 12, 7, 1.5), 'n', { tint: 'aqua', flush: true })],
  'media-optical': disc,
  'media-removable': [P(r4(7, 1.75, 10, 7.5, 1.4, 1.4, .3, .3), 'b', { tint: 'mist' }), H('M10.250 4.9h.01M13.750 4.9h.01', { w: 1.7, tint: 'slate' }), P(r4(4.75, 8, 14.5, 14.25, 1.5, 1.5, 4, 4), 'b', { tint: 'slate' }), H('M12 13.25v4', { w: 2, tint: 'aqua' })],
  microphone: [L('M5 11.5a7 7 0 0 0 14 0M12 18.5V21.500M8.500 21.5h7', 'b', { w: 2.2, tint: 'steel' }), P(rr(8, 1.5, 8, 13.5, 4), 'n', { tint: 'aqua' }), H('M11 5.5h2M11 8.5h2', { w: 1.3, tint: 'white' })],
  phone: [P(rr(5.25, 1.25, 13.5, 21.5, 3.2), 'b', { tint: 'slate' }), H(rr(7, 3, 10, 18, 1.7), { solid: true, tint: 'aqua' }), P(rr(10, 4.4, 4, 1.4, .7), 'b', { tint: 'ink', flush: true }), P(rr(9.5, 18.3, 5, 1.1, .55), 'b', { tint: 'white', flush: true })],
  printer,
  'printer-network': [...printer.slice(0, 2), H(ci(18.4, 9.7, 1.05), { solid: true, tint: 'aqua' }), P(ci(16.75, 17.5, 5), 'n', { tint: 'aqua' }), H(ci(16.75, 17.5, 3.1) + 'M13.700 17.5h6.100M16.750 14.4c-1.8 1.8-1.8 4.4 0 6.2M16.750 14.4c1.800 1.8 1.8 4.4 0 6.2', { w: .9, tint: 'white' })],
  scanner: [L('M4.250 9.25L19.250 3.5', 'n', { w: 3.2, tint: 'aqua' }), P(rr(1.5, 11.9, 21, 9.1, 2.8), 'b', { tint: 'slate' }), H('M5.500 16.45h7.500', { w: 1.6, tint: 'mist' }), H(ci(18.25, 16.45, 1.25), { solid: true, tint: 'aqua' })],
};

const status = {
  'avatar-default': [P(ci(12, 12, 10.5), 'b', { tint: 'slate' }), H(ci(12, 9.5, 3.9) + 'M5.250 18.9c.8-3 3.5-4.7 6.75-4.7s5.950 1.7 6.75 4.7A10.400 10.4 0 0 1 12 21a10.400 10.4 0 0 1-6.75-2.1z', { solid: true, tint: 'aqua' })],
  'folder-open': open,
  'image-loading': file('mist', 'steel', H('M8.200 15.5h.01M12 15.5h.01M15.800 15.5h.01', { w: 2.2 })),
  'image-missing': file('red', 'blush', H('M9.250 12.75l5.500 5.5M14.750 12.75l-5.5 5.5', { w: 2 })),
  'user-trash-full': tint(trash(true), 'steel', 'aqua'),
};

export const COLOR = { places, mimetypes, devices, status };

/** Pieces as paths, each in its tone, on a square `size` pixels wide. */
export function paint(pieces, tones, size) {
  const round = (v) => Math.round(((v * size) / 24) * 100) / 100;
  return bake(pieces).filter(({ rings }) => rings.length).map(({ tint: tone, rings }) => {
    if (!tones[tone]) throw new Error(`no tone called ${tone}`);
    return `<path fill="${tones[tone]}" fill-rule="evenodd" d="${rings.map((ring) => `M${ring.map(([x, y]) => `${round(x)} ${round(y)}`).join('L')}z`).join('')}"/>`;
  }).join('');
}

/** One icon as a full-colour SVG. */
export function color(pieces) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE}" height="${SIZE}" viewBox="0 0 ${SIZE} ${SIZE}">${paint(pieces, TONES, SIZE)}</svg>\n`;
}

/** Every file of the theme: `[path, content]`. */
export function files() {
  return Object.entries(COLOR).flatMap(([group, icons]) => Object.entries(icons).map(([name, pieces]) => [`${group}/${name}.svg`, color(pieces)]));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = process.argv[2];
  if (!out) throw new Error('usage: node desktop/color.mjs OUTPUT');
  const all = files();
  for (const [path, content] of all) {
    mkdirSync(join(out, path, '..'), { recursive: true });
    writeFileSync(join(out, path), content);
  }
  console.log(`${all.length} files`);
}
