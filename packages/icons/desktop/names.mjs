// The icons a desktop asks for by name (the freedesktop icon names GTK, GNOME Shell and their apps
// use), each drawn with the grammar of the suite icons. One name, one list of pieces.
import { H, L, P, ci, r4, rp, rr } from '../suite/kit.mjs';
import {
  BOLT, EYES, PLUG, SPEAKER, added, alert, bars, battery, bluetooth, bow, busy, charging, done, face, failed, faint, folder, gone, locked,
  microphone, off, page, plugged, suite as s, triangle, volume, wifi,
} from './parts.mjs';

const b = 'b';
const n = 'n';
const hole = (d) => H(d, { solid: true });

// Shapes used by several names.
const chevron = { up: 'M5 15.5l7-7 7 7', down: 'M5 8.5l7 7 7-7', left: 'M15.5 5l-7 7 7 7', right: 'M8.5 5l7 7-7 7' };
const go = (to) => [L(chevron[to], n, { w: 3.1 })];
const pan = (to) => [P({ up: triangle(5, 8, 14, 8.5, 'up'), down: triangle(5, 8, 14, 8.5, 'down'), left: triangle(7.5, 5, 8.5, 14, 'left'), right: triangle(8, 5, 8.5, 14, 'right') }[to], n)];
const toEnd = (to) => [
  L({ up: 'M5.5 13.5l6.5-6.5 6.5 6.5M12 8v12', down: 'M5.5 10.5l6.5 6.5 6.5-6.5M12 16V4', left: 'M13.5 5.5L7 12l6.5 6.5', right: 'M10.5 5.5L17 12l-6.5 6.5' }[to], b, { w: 2.8 }),
  L({ up: 'M4.5 3.25h15', down: 'M4.5 20.75h15', left: 'M3.25 5v14', right: 'M20.75 5v14' }[to], n, { w: 2.6 }),
];
const undo = [L('M8.25 3.25L3.25 8.25l5 5', n, { w: 2.8, g: 1 }), L('M4 8.25h10.25a5.9 5.9 0 0 1 0 11.8H8', b, { w: 2.8, g: 1 })];
const flip = (pieces) => pieces.map((p) => ({ ...p, flip: !p.flip }));
const phone = [P(rr(6, 1.75, 12, 20.5, 3)), hole(rr(8.25, 4.5, 7.5, 11.5, 1)), H('M10.75 19.1h2.5', { w: 1.7 })];
const tablet = [P(rr(3, 2, 18, 20, 3)), hole(rr(5.4, 4.4, 13.2, 12.7, 1)), H('M10.5 19.6h3', { w: 1.6 })];
const laptop = [P(rr(3.5, 4, 17, 12, 2.5)), hole(rr(5.9, 6.4, 12.2, 7.2, .8)), P(rr(1.25, 17.5, 21.5, 3.25, 1.6), n)];
const screen = s('monitor');
const mouse = [P('M11.25 2v6.75a1 1 0 0 1-1 1H5.5V8.5a6.5 6.5 0 0 1 5.75-6.5z', n), P('M12.75 2v6.75a1 1 0 0 0 1 1h4.75V8.5A6.5 6.5 0 0 0 12.75 2z'), P('M5.5 11.25h13v4.25a6.5 6.5 0 0 1-13 0z')];
const touchpad = [P(r4(2.25, 3.5, 19.5, 11, 3.5, 3.5, .5, .5)), P(r4(2.25, 16, 9, 4.5, .5, .5, .5, 3.5)), P(r4(12.75, 16, 9, 4.5, .5, .5, 3.5, .5), n)];
const gamepad = [P('M7 5.5h10a5 5 0 0 1 4.9 4l1 5.2c.5 2.6-2.6 4.3-4.5 2.5l-2.2-2.2H7.8l-2.2 2.2c-1.9 1.8-5 .1-4.5-2.5l1-5.2A5 5 0 0 1 7 5.5z'), H('M7.75 8.25v4M5.75 10.25h4', { w: 1.7 }), hole(ci(14.75, 11.3, 1.15) + ci(17.2, 9.2, 1.15))];
const stick = (label) => [P(r4(7, 8.75, 10, 13, 1, 1, 3, 3)), ...(label ? [H(label, { w: 1.6 })] : []), P(rr(8.75, 2.25, 6.5, 5, 1.2), n), H('M10.9 4.5h.01M13.1 4.5h.01', { w: 1.3, node: true })];
const card = [P('M6.5 2h7.7c.6 0 1.2.2 1.6.7l3 3.2c.5.5.7 1.1.7 1.8V19a3 3 0 0 1-3 3h-10a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z'), H('M7.5 5.5v3M10.5 5.5v3M13.5 5.5v3', { w: 1.5 }), P(rr(6.5, 13, 10, 6, 1.2), n, { flush: true })];
const cardCut = [P('M6.5 2h7.7c.6 0 1.2.2 1.6.7l3 3.2c.5.5.7 1.1.7 1.8V19a3 3 0 0 1-3 3h-10a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z'), H('M7.75 5.25v3.5M11 5.25v3.5M14.25 6.25v2.5', { w: 1.6 }), H('M7.5 14h8M7.5 18h5', { w: 1.7 })];
const optical = s('disc');
const driveWith = (...mark) => [...s('drive').slice(0, 2), ...mark];
const optDrive = [P(rr(2.25, 12.5, 19.5, 7.5, 2.8)), H('M5.75 16.25h7', { w: 1.7 }), P('M4.5 11a7.5 7.5 0 0 1 15 0z', n), H(ci(12, 11, 1.7), { solid: true, node: true })];
const simCard = [P('M6.5 2h7.3c.7 0 1.3.3 1.8.8l3.6 3.6c.5.5.8 1.1.8 1.8V19a3 3 0 0 1-3 3H6.5a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z'), hole(rr(7, 10.5, 9.5, 8, 1.8)), P(rr(8.5, 12, 6.5, 5, .8), n, { flush: true })];
const satellite = s('network');
const vpn = s('key');
const wired = [P(rr(3, 3, 18, 13, 3)), hole('M7.5 6.25h9v5.25h-2.25v2h-4.5v-2H7.5z'), L('M12 17.5v4', n, { w: 2.8 })];
const printer = s('print');
const sunSmall = (x, y, r) => [L([0, 45, 90, 135, 180, 225, 270, 315].map((a) => { const [c, d] = [Math.cos((a * Math.PI) / 180), Math.sin((a * Math.PI) / 180)]; return `M${(x + c * (r + 2.6)).toFixed(2)} ${(y + d * (r + 2.6)).toFixed(2)}L${(x + c * (r + 3.7)).toFixed(2)} ${(y + d * (r + 3.7)).toFixed(2)}`; }).join(''), n, { w: 1.8 }), P(ci(x, y, r), n)];
const CLOUD = 'M6 21.75a4.5 4.5 0 0 1-.5-8.95A5.9 5.9 0 0 1 16.7 14a3.95 3.95 0 0 1-1.2 7.75z';
const HIGH = 'M6.75 14a4.5 4.5 0 0 1-.4-8.97A6.4 6.4 0 0 1 18.5 6.4 3.9 3.9 0 0 1 17.75 14z';
const crescent = (x, y, k) => `M${x} ${y}a${7 * k} ${7 * k} 0 1 0 ${8 * k} ${8 * k}a${6.2 * k} ${6.2 * k} 0 0 1 ${-8 * k} ${-8 * k}z`;
const MOON = 'M9.7 2.7A9.7 9.7 0 1 0 21.3 14.3c.4-1-.7-1.9-1.6-1.3a7 7 0 0 1-8.7-8.7c.6-.9-.3-2-1.3-1.6z';
const starAt = (x, y, r) => rp(Array.from({ length: 10 }, (_, i) => { const a = (i * Math.PI) / 5 - Math.PI / 2; const q = i % 2 ? r * .48 : r; return [x + q * Math.cos(a), y + q * Math.sin(a), i % 2 ? .5 : 1]; }), 1);
const STAR = s('star');
const person = s('user');
const bell = [s('bell')[0], L('M9.75 21.5h4.5', n, { w: 2.3 })];
const pinMark = [P('M12 1.75a8 8 0 0 0-8 8c0 4.9 4.4 8.9 6.7 11.9a1.65 1.65 0 0 0 2.6 0C15.6 18.65 20 14.65 20 9.75a8 8 0 0 0-8-8z'), hole(ci(12, 9.75, 4.4)), P(ci(12, 9.75, 2.5), n, { flush: true })];
const camera = s('camera');
const lines = (...rows) => rows.map(([d, role = b]) => L(d, role, { w: 2.6 }));
const align = (x1, x2) => lines(['M3.25 4.5h17.5'], [`M${x1} 9.5H${x2}`, n], ['M3.25 14.5h17.5'], [`M${x1} 19.5H${x2}`, n]);
const list3 = lines(['M3.25 5.5h17.5'], ['M3.25 12h17.5'], ['M3.25 18.5h17.5', n]);
const clipboard = s('paste');
const windowMark = [P(rr(2.5, 3, 19, 18, 4)), hole(r4(4.9, 8.3, 14.2, 10.3, .8, .8, 2, 2)), H('M6 5.7h.01M9 5.7h.01', { w: 1.7 })];
const expand = [L('M14 3.75h6.25V10', n, { w: 2.9 }), L('M10 20.25H3.75V14', b, { w: 2.9 })];
const shrink = [L('M20 9.75h-5.75V4', n, { w: 2.9 }), L('M4 14.25h5.75V20', b, { w: 2.9 })];
const shield = 'M12 2.2l7.3 2.7A2.6 2.6 0 0 1 21 7.35v4.15c0 5-3.2 8.6-8.1 10.4a2.6 2.6 0 0 1-1.8 0C6.2 20.1 3 16.5 3 11.5V7.35A2.6 2.6 0 0 1 4.7 4.9z';
const bubble = 'M6 3h12a4 4 0 0 1 4 4v6.5a4 4 0 0 1-4 4h-5.5l-4.3 3.9c-.7.6-1.7.1-1.7-.8v-3.1H6a4 4 0 0 1-4-4V7a4 4 0 0 1 4-4z';
const handset = 'M7.2 3.1l1.7 3.7c.3.7.2 1.5-.4 2L6.9 10.2a13.5 13.5 0 0 0 6.9 6.9l1.4-1.6c.5-.6 1.3-.7 2-.4l3.7 1.7c.8.4 1.2 1.2 1 2l-.5 1.9c-.2.9-1 1.5-1.9 1.5A17.6 17.6 0 0 1 1.8 4.5c0-.9.6-1.7 1.5-1.9l1.9-.5c.8-.2 1.6.2 2 1z';
const hang = [P('M12 8.5c-3.7 0-7 1.1-9.3 3a2.6 2.6 0 0 0-.7 2.7l.6 1.8c.3.9 1.2 1.4 2.1 1.2l3-.7c.8-.2 1.4-.9 1.4-1.7v-1.5a11.5 11.5 0 0 1 5.8 0v1.5c0 .8.6 1.5 1.4 1.7l3 .7c.9.2 1.8-.3 2.1-1.2l.6-1.8a2.6 2.6 0 0 0-.7-2.7c-2.3-1.9-5.6-3-9.3-3z', n)];
const emblemHeart = s('heart');
const share3 = s('share');
const gear = s('settings');
const puzzle = [P('M9 3.9a2.5 2.5 0 0 1 5 0c0 .5-.1.9-.3 1.3-.2.4 0 .8.5.8h2.3A2.5 2.5 0 0 1 19 8.5v2c0 .5.4.7.8.5a2.5 2.5 0 1 1 0 4.5c-.4-.2-.8 0-.8.5v3a2.5 2.5 0 0 1-2.5 2.5h-10A2.5 2.5 0 0 1 4 19V8.5A2.5 2.5 0 0 1 6.5 6h2.3c.5 0 .7-.4.5-.8-.2-.4-.3-.8-.3-1.3z', n)];
const PLANE = 'M12 1.75c1.3 0 2.2 1.3 2.2 3v3.7l7 4.2c.5.3.8.8.8 1.4v.9c0 .6-.6 1-1.2.8l-6.6-2-.4 3.9 2.2 1.7c.3.2.4.5.4.9v.7c0 .5-.5.9-1 .7L12 20.8l-3.4.9c-.5.2-1-.2-1-.7v-.7c0-.4.1-.7.4-.9l2.2-1.7-.4-3.9-6.6 2c-.6.2-1.2-.2-1.2-.8v-.9c0-.6.3-1.1.8-1.4l7-4.2V4.75c0-1.7.9-3 2.2-3z';
const TOOLS = [P('M14.5 3.3a5 5 0 0 1 3.3-.8c.6.1.8.8.4 1.2l-2 2.1.4 1.9 1.9.4 2.1-2c.4-.4 1.1-.2 1.2.4a5.2 5.2 0 0 1-6.8 5.8l-7.4 7.7a2.55 2.55 0 0 1-3.6-3.6L11.7 9a5.2 5.2 0 0 1 2.8-5.7z', n), P('M3.3 3.1L6 4l1.2 2.6 3 3-1.9 1.9-3-3L2.7 7.3 1.8 4.6zM15.5 14.3l5.2 5.1a1.7 1.7 0 0 1-2.5 2.5l-5.1-5.2z')];
const network2 = [L('M8 20V5.5M8 4.25L3.75 8.7M8 4.25l4.25 4.45', n, { w: 2.7, up: true }), L('M16.5 4v14.5M16.5 19.75l-4.25-4.45M16.5 19.75l4.25-4.45', b, { w: 2.7 })];
const upArrow = [L('M12 20.5V4.5M12 3.75L5.5 10.3M12 3.75l6.5 6.55', n, { w: 2.9 })];
const downArrow = [L('M12 3.5v16M12 20.25l-6.5-6.55M12 20.25l6.5-6.55', n, { w: 2.9 })];
const grid9 = [P([4.5, 12, 19.5].flatMap((x) => [4.5, 12, 19.5].map((y) => ci(x, y, 2.35))).slice(0, 8).join('')), P(ci(19.5, 19.5, 2.35), n)];
const grid4 = s('grid-view');
const checked = [P(rr(2.75, 2.75, 18.5, 18.5, 5)), H('M7.3 12.4l3.3 3.3 6.2-7', { w: 2.6 })];
const box = [P(rr(2.75, 2.75, 18.5, 18.5, 5)), hole(rr(5.2, 5.2, 13.6, 13.6, 2.7))];
const ringShape = [P(ci(12, 12, 9.25)), hole(ci(12, 12, 6.8))];
const landscape = (at) => [P(rr(2, 6, 20, 12, 3)), hole(rr(5, 8.3, 14, 7.4, 1)), P(ci(at, 12, 1), n, { flush: true, g: 1 })];

const volumeRow = { 'audio-volume-muted': s('mute'), 'audio-volume-low': volume(0), 'audio-volume-medium': volume(1), 'audio-volume-high': volume(2), 'audio-volume-overamplified': [SPEAKER, L('M18.75 6.25v7', n, { w: 2.7 }), P(ci(18.75, 17.6, 1.7), n)] };

export const DESKTOP = {
  actions: {
    'action-unavailable': [L(`${ci(12, 12, 8.25)}`, b, { w: 2.8 }), L('M6.5 6.5l11 11', n, { w: 2.6 })],
    'address-book-new': added(s('book')),
    'application-exit': s('log-out'),
    'appointment-new': added(s('clock').slice(0, 1).concat(L('M12 6.75V12', n, { w: 2.2 }))),
    'bookmark-new': added(s('bookmark')),
    'call-start': [P(handset, n)],
    'call-stop': hang,
    'camera-switch': [camera[0], H('M8.3 12.3a4 4 0 0 1 7-1.7M15.7 13.7a4 4 0 0 1-7 1.7M15.7 8.6v2.3h-2.3M8.3 17.4v-2.3h2.3', { w: 1.4 })],
    'chat-message-new': [P(bubble), L('M12 6.75v7M8.5 10.25h7', n, { w: 2.4 })],
    'color-select': s('eyedropper'),
    'contact-new': added(person),
    'document-edit': s('pencil'),
    'document-new': [page()[0], page()[1], H('M12 12.25v6.5M8.75 15.5h6.5', { w: 1.9 })],
    'document-open': s('open'),
    'document-open-recent': s('history'),
    'document-page-setup': s('page-size'),
    'document-print': printer,
    'document-print-preview': s('preview'),
    'document-properties': s('properties'),
    'document-revert': undo,
    'document-save': s('save'),
    'document-save-as': s('save-as'),
    'document-send': s('share'),
    'edit-clear': [P('M9.2 4.5h9.55A3.25 3.25 0 0 1 22 7.75v8.5a3.25 3.25 0 0 1-3.25 3.25H9.2c-.9 0-1.7-.4-2.3-1.1l-4.3-5a2.2 2.2 0 0 1 0-2.8l4.3-5c.6-.7 1.4-1.1 2.3-1.1z', n), H('M11 9l5.5 6M16.5 9L11 15', { w: 2, node: true })],
    'edit-clear-all': s('eraser'),
    'edit-copy': s('copy'),
    'edit-cut': s('cut'),
    'edit-delete': s('delete'),
    'edit-find': s('search'),
    'edit-find-replace': s('replace'),
    'edit-paste': clipboard,
    'edit-redo': flip(undo),
    'edit-undo': undo,
    'edit-select': s('select'),
    'edit-select-all': s('marquee'),
    'error-correct': [L('M12.5 19.5H8.75L2.9 13.6a2 2 0 0 1 0-2.8l7.3-7.3', b, { w: 2.4, dim: true }), ...s('eraser')].slice(1),
    'find-location': [L(ci(12, 12, 7), b, { w: 2.6 }), L('M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22', b, { w: 2.6, g: 1 }), P(ci(12, 12, 3), n)],
    'folder-new': s('folder-plus'),
    'font-select': s('text'),
    'format-indent-less': [...lines(['M3.25 4.5h17.5'], ['M12 9.5h8.75'], ['M12 14.5h8.75'], ['M3.25 19.5h17.5']), P(triangle(2.75, 8, 6, 8, 'left'), n)],
    'format-indent-more': [...lines(['M3.25 4.5h17.5'], ['M12 9.5h8.75'], ['M12 14.5h8.75'], ['M3.25 19.5h17.5']), P(triangle(2.75, 8, 6, 8, 'right'), n)],
    'format-justify-left': align(3.25, 13),
    'format-justify-center': align(7, 17),
    'format-justify-right': align(11, 20.75),
    'format-justify-fill': align(3.25, 20.75),
    'format-text-bold': [L('M7 4.25h6a3.7 3.7 0 0 1 0 7.4H7zM7 11.65h7a4.05 4.05 0 0 1 0 8.1H7z', n, { w: 3.4 })],
    'format-text-italic': [L('M10 4.25h8M6 19.75h8M14.25 4.25l-4.5 15.5', n, { w: 2.9 })],
    'format-text-underline': [L('M6 3.25v7.5a6 6 0 0 0 12 0v-7.5', b, { w: 2.9 }), L('M5 20.75h14', n, { w: 2.6 })],
    'format-text-strikethrough': [L('M17.25 7.25c0-2.3-2.2-3.75-5.25-3.75S6.75 5 6.75 7.25 8.5 10.5 12 11.5s5.25 2.25 5.25 5S15 20.5 12 20.5s-5.25-1.5-5.25-3.75', b, { w: 2.7 }), L('M3 12h18', n, { w: 2.3 })],
    'format-text-direction': [L('M10 3.75h9M12.5 3.75v11M17 3.75v11M12.5 9.5H10A2.9 2.9 0 0 1 10 3.75', b, { w: 2.2 }), L('M4 19.75h14.5M16.25 17.25l2.75 2.5-2.75 2.5', n, { w: 2 })],
    'format-text-direction-ltr': [L('M10 3.75h9M12.5 3.75v11M17 3.75v11M12.5 9.5H10A2.9 2.9 0 0 1 10 3.75', b, { w: 2.2 }), L('M4 19.75h14.5M16.25 17.25l2.75 2.5-2.75 2.5', n, { w: 2 })],
    'format-text-plaintext': [L('M4.5 7V4.25h15V7M12 4.25v15.5M9 19.75h6', n, { w: 2.9 })],
    'format-text-rich': s('text-color'),
    'go-up': go('up'), 'go-down': go('down'), 'go-previous': go('left'), 'go-next': go('right'),
    'go-top': toEnd('up'), 'go-bottom': toEnd('down'), 'go-first': toEnd('left'), 'go-last': toEnd('right'),
    'go-home': s('home'),
    'go-jump': s('step-over'),
    'help-about': s('info'),
    'insert-image': s('image'),
    'insert-link': s('link'),
    'insert-object': s('object'),
    'insert-text': s('add-text'),
    'list-add': [L('M12 4v16M4 12h16', n, { w: 3.2 })],
    'list-remove': [L('M4 12h16', n, { w: 3.2 })],
    'list-remove-all': [...lines(['M3.25 5.5h17.5'], ['M3.25 12h8'], ['M3.25 18.5h8']), L('M14.5 13l6 6M20.5 13l-6 6', n, { w: 2.5 })],
    'mail-forward': s('forward'),
    'mail-mark-important': [P(ci(12, 12, 9.75)), L('M12 6.75v6', n, { w: 2.8, g: 1 }), P(ci(12, 17, 1.65), n, { g: 1 })],
    'mail-mark-junk': [L('M8.4 2.75h7.2l5.65 5.65v7.2l-5.65 5.65H8.4L2.75 15.6V8.4z', b, { w: 2.2 }), L('M9 9l6 6M15 9l-6 6', n, { w: 2.5 })],
    'mail-mark-notjunk': s('success'),
    'mail-message-new': added(s('mail')),
    'mail-reply-all': s('reply-all'),
    'mail-reply-sender': s('reply'),
    'mail-send': s('send'),
    'mail-send-receive': s('swap'),
    'mark-location': pinMark,
    'media-eject': [P(triangle(3, 2.75, 18, 11.5, 'up'), n), P(rr(3, 16.5, 18, 4.5, 1.6))],
    'media-playback-pause': s('pause'), 'media-playback-start': s('play'), 'media-playback-stop': s('stop'),
    'media-record': [P(ci(12, 12, 9), n)],
    'media-seek-backward': flip(s('fast-forward')), 'media-seek-forward': s('fast-forward'),
    'media-skip-backward': s('skip-previous'), 'media-skip-forward': s('skip-next'),
    'media-view-subtitles': s('subtitles'),
    'object-flip-horizontal': s('flip'), 'object-flip-vertical': s('flip-vertical'),
    'object-rotate-left': s('rotate-ccw'), 'object-rotate-right': s('rotate'),
    'object-select': [L('M4 12.75l5.5 5.5L20.25 6.5', n, { w: 3.3 })],
    'open-menu': list3,
    'process-stop': s('error'),
    'selection-mode': s('check-square'),
    'send-to': s('send'),
    'sidebar-show': s('sidebar'), 'sidebar-show-right': s('panel-right'),
    'star-new': added(STAR),
    'system-log-out': s('log-out'),
    'system-reboot': s('refresh'),
    'system-run': gear,
    'system-search': s('search'),
    'system-shutdown': s('power'),
    'system-switch-user': [P(ci(9, 7, 4.25), n), P('M2 18.75a7 7 0 0 1 14 0 1.6 1.6 0 0 1-1.6 1.75H3.6A1.6 1.6 0 0 1 2 18.75z'), L('M17 4.5h5M20 2.25l2.25 2.25L20 6.75M22 11h-5M19 8.75L16.75 11 19 13.25', b, { w: 1.7 })],
    'tab-new': [P('M6 4h12a3 3 0 0 1 3 3v13.5H3V7a3 3 0 0 1 3-3z'), L('M12 8v8M8 12h8', n, { w: 2.5 })],
    'tools-check-spelling': s('spellcheck'),
    'value-decrease': [L('M4 12h16', n, { w: 3.2 })], 'value-increase': [L('M12 4v16M4 12h16', n, { w: 3.2 })],
    'view-app-grid': grid9,
    'view-conceal': s('eye-off'), 'view-reveal': s('view'),
    'view-continuous': [P(r4(4, 1.75, 16, 9, .5, .5, 2.5, 2.5)), P(r4(4, 13.25, 16, 9, 2.5, 2.5, .5, .5), n)],
    'view-dual': [P(rr(2, 3.5, 9.25, 17, 2.5)), P(rr(12.75, 3.5, 9.25, 17, 2.5), n)],
    'view-paged': [P(rr(5, 2, 14, 20, 3), n)],
    'view-fullscreen': expand, 'view-restore': shrink,
    'view-grid': grid4,
    'view-list': list3, 'view-list-bullet': s('list'),
    'view-list-ordered': [L('M11 5.5h9.75M11 12h9.75M11 18.5h9.75', b, { w: 2.6 }), L('M3.25 4.25l1.75-1V8M3 15.75c.4-1.3 3-1.3 3 .4 0 1.4-3 2.5-3 4.1h3.25', n, { w: 1.8 })],
    'view-mirror': s('flip'),
    'view-more': [P(ci(12, 4.6, 2.3) + ci(12, 12, 2.3)), P(ci(12, 19.4, 2.3), n)], 'view-more-horizontal': s('more-horizontal'),
    'view-pin': s('pin'),
    'view-refresh': s('refresh'),
    'view-sort-ascending': s('sort-ascending'), 'view-sort-descending': s('sort-descending'),
    'view-wrapped': s('wrap-text'),
    'zoom-in': s('zoom'), 'zoom-out': s('zoom-out'), 'zoom-original': s('zoom-actual'), 'zoom-fit-best': s('fit'),
  },
  ui: {
    'checkbox-checked': checked, checkbox: box, 'checkbox-mixed': [P(rr(2.75, 2.75, 18.5, 18.5, 5)), H('M7.5 12h9', { w: 2.7 })],
    'radio-checked': [...ringShape, P(ci(12, 12, 4.3), n, { flush: true })], radio: ringShape, 'radio-mixed': [P(ci(12, 12, 9.25)), H('M7.75 12h8.5', { w: 2.7 })],
    'focus-legacy-systray': [P(rr(2.25, 3, 19.5, 18, 3.5)), hole(rr(4.6, 5.3, 14.8, 13.4, 1.6)), P(rr(6, 13.5, 7, 4, 1), n, { flush: true })],
    'focus-top-bar': [P(rr(2.25, 3, 19.5, 18, 3.5)), hole(rr(4.6, 5.3, 14.8, 13.4, 1.6)), P(rr(6, 6.7, 12, 3, .8), n, { flush: true })],
    'focus-windows': s('switch-windows'),
    'list-drag-handle': [P([5, 12, 19].flatMap((y) => [ci(8, y, 2.1), ci(16, y, 2.1)]).join(''), n)],
    'pan-up': pan('up'), 'pan-down': pan('down'), 'pan-start': pan('left'), 'pan-end': pan('right'),
    'selection-start': [P('M12 2v13.5a5.5 5.5 0 1 1-5.5-5.5H12z', n)], 'selection-end': [P('M12 2v8h5.5A5.5 5.5 0 1 1 12 15.5z', n)],
    'window-close': [L('M5.5 5.5l13 13M18.5 5.5l-13 13', n, { w: 2.9 })],
    'window-maximize': expand, 'window-restore': shrink, 'window-minimize': [L('M4.5 12h15', n, { w: 2.9 })],
    'window-new': added(windowMark),
  },
  status: {
    'airplane-mode': [P(PLANE, n)],
    'airplane-mode-disabled': off([P(PLANE)]),
    'process-working': [L(bow(12, 12, 8.5, 75, 0), n, { w: 2.9 }), L(bow(12, 12, 8.5, 72, 180), b, { w: 2.9, dim: true })],
    alarm: [P(ci(12, 13, 8)), L('M12 8.75V13l2.9 1.9', n, { w: 2.2 }), L('M2.75 6.5l3.5-3M21.25 6.5l-3.5-3', n, { w: 2.6 })],
    'appointment-missed': failed(s('calendar').slice(0, 3)), 'appointment-soon': alert(s('calendar').slice(0, 3)),
    ...volumeRow,
    'auth-sim-locked': locked(simCard.slice(0, 1)), 'auth-sim-missing': off(simCard.slice(0, 1)),
    'avatar-default': person,
    'battery-action': [P(rr(5, 3, 14, 19, 3.25)), H('M8.25 17.5h7.5M8.25 13.5h7.5', { w: 1.8 }), P(rr(9, 1, 6, 3, 1), n)],
    'battery-caution': [...battery(0), P(ci(10.75, 15, 1.2), n, { flush: true, state: 'error' }), L('M10.75 9v2.8', n, { w: 2, flush: true, state: 'error' })],
    'battery-low': battery(20), 'battery-missing': [...battery(0), L('M8.5 9.9l4.5 4.2M13 9.9l-4.5 4.2', n, { w: 1.9, flush: true })],
    ...Object.fromEntries(Array.from({ length: 11 }, (_, i) => i * 10).flatMap((k) => [
      [`battery-level-${k}`, battery(k)], [`battery-level-${k}-${k === 100 ? 'charged' : 'charging'}`, charging(k)], [`battery-level-${k}-plugged-in`, plugged(k)],
    ])),
    'bluetooth-active': bluetooth, 'bluetooth-acquiring': busy(bluetooth), 'bluetooth-disabled': off(bluetooth), 'bluetooth-disconnected': faint(bluetooth), 'bluetooth-hardware-disabled': off(bluetooth),
    'call-incoming': [P(handset), L('M21 3l-6.5 6.5M14 4.5v5.5h5.5', n, { w: 2.3 })],
    'call-outgoing': [P(handset), L('M14.25 9.75l6-6M15.5 3h5.5v5.5', n, { w: 2.3 })],
    'call-missed': [P(handset), L('M14.5 3.5l6 6M20.5 3.5l-6 6', n, { w: 2.3, state: 'error' })],
    'camera-disabled': off(camera.slice(0, 1).concat(hole(ci(12, 13, 4)))), 'camera-hardware-disabled': off(camera.slice(0, 1).concat(hole(ci(12, 13, 4)))),
    'changes-allow': s('unlock'), 'changes-prevent': s('lock'), 'channel-insecure': s('unlock'), 'channel-secure': s('lock'),
    'computer-fail': [P(rr(2.25, 3, 19.5, 13.5, 3)), L('M9 7l6 5.5M15 7l-6 5.5', n, { w: 2.4, state: 'error' }), L('M7.5 20.25h9', b, { w: 2.6 })],
    'content-loading': [P(ci(4.6, 12, 2.3) + ci(12, 12, 2.3)), P(ci(19.4, 12, 2.3), n)],
    'daytime-sunrise': [L('M2.5 20.5h19', b, { w: 2.5 }), L('M3.25 13.5l1.5.6M20.75 13.5l-1.5.6M6 7.75l1.3 1.3M18 7.75l-1.3 1.3', b, { w: 2.2 }), P('M7 17a5 5 0 0 1 10 0z', n), L('M12 8.5V3.25M9.5 5.5L12 3l2.5 2.5', n, { w: 2 })],
    'daytime-sunset': [L('M2.5 20.5h19', b, { w: 2.5 }), L('M3.25 13.5l1.5.6M20.75 13.5l-1.5.6M6 7.75l1.3 1.3M18 7.75l-1.3 1.3', b, { w: 2.2 }), P('M7 17a5 5 0 0 1 10 0z', n), L('M12 3v5.25M9.5 6L12 8.5 14.5 6', n, { w: 2 })],
    'dialog-error': s('error'), 'dialog-information': s('info'), 'dialog-password': s('key'), 'dialog-question': s('help'), 'dialog-warning': s('warning'),
    'display-brightness': s('sun'),
    'keyboard-brightness': [L('M12 2.5v2M4.5 5.5l1.4 1.4M19.5 5.5l-1.4 1.4', n, { w: 2.2 }), P(rr(1.75, 9.5, 20.5, 11.5, 3)), H('M6 13.2h.01M10 13.2h.01M14 13.2h.01M18 13.2h.01M8.5 17.3h7', { w: 2 })],
    'folder-drag-accept': s('open'), 'folder-open': s('open'), 'folder-visiting': s('open'),
    'image-loading': busy(s('image')), 'image-missing': off(s('image').slice(0, 1)),
    'location-services-active': s('send').map((p) => ({ ...p, d: 'M20.8 3.2c.6.6.7 1.3.4 2L15 20.3c-.6 1.4-2.6 1.3-3-.2l-1.5-5.1a2.3 2.3 0 0 0-1.5-1.5L3.9 12c-1.5-.4-1.6-2.4-.2-3l15.1-6.2c.7-.3 1.4-.2 2 .4z' })),
    'location-services-disabled': off([P('M20.8 3.2c.6.6.7 1.3.4 2L15 20.3c-.6 1.4-2.6 1.3-3-.2l-1.5-5.1a2.3 2.3 0 0 0-1.5-1.5L3.9 12c-1.5-.4-1.6-2.4-.2-3l15.1-6.2c.7-.3 1.4-.2 2 .4z')]),
    'mail-attachment': s('attach'), 'mail-unread': s('mail'),
    'mail-read': [P('M4.8 11.2L12 16l7.2-4.8c1-.7 2.3 0 2.3 1.2v6A3.1 3.1 0 0 1 18.4 21.5H5.6A3.1 3.1 0 0 1 2.5 18.4v-6c0-1.2 1.3-1.9 2.3-1.2z'), P('M10.6 2.9a2.5 2.5 0 0 1 2.8 0l5.5 3.7c.8.5.8 1.7 0 2.2l-5.7 3.7a2.2 2.2 0 0 1-2.4 0L5.1 8.8c-.8-.5-.8-1.7 0-2.2z', n)],
    'mail-replied': s('reply'),
    'media-playlist-consecutive': [L('M3 6h11M3 12h7M3 18h7', b, { w: 2.6 }), L('M14 18h6.5M17.75 14.5l3.5 3.5-3.5 3.5', n, { w: 2.4 })],
    'media-playlist-repeat': s('repeat'),
    'media-playlist-repeat-song': [L('M3.5 11.5V9.25A3.5 3.5 0 0 1 7 5.75h9.5M13.5 2.25L17 5.75l-3.5 3.5', b, { w: 2.5 }), L('M20.5 13v1.75a3.5 3.5 0 0 1-3.5 3.5H4M7.25 14.75l-3.5 3.5 3.5 3.5', b, { w: 2.5 }), L('M19.8 4.2l1.7-1.2v7', n, { w: 2.1 })],
    'media-playlist-shuffle': [L('M2.75 17.75h2.5c1.5 0 2.7-.7 3.5-1.9l5-7.7a4.2 4.2 0 0 1 3.5-1.9h3M17.5 2.75l3.5 3.5-3.5 3.5', n, { w: 2.5 }), L('M2.75 6.25h2.5c1.4 0 2.6.6 3.4 1.7M14 16.2a4.2 4.2 0 0 0 3.3 1.55h3M17.5 14.25l3.5 3.5-3.5 3.5', b, { w: 2.5 })],
    'microphone-disabled': off(s('microphone')), 'microphone-hardware-disabled': off(s('microphone')),
    'microphone-sensitivity-high': microphone(1), 'microphone-sensitivity-medium': microphone(.6), 'microphone-sensitivity-low': microphone(.35), 'microphone-sensitivity-muted': off(s('microphone')),
    ...Object.fromEntries(Object.entries({ '2g': 'M3.5 9c.3-3.5 6-3.3 6 0 0 3-6 4.5-6 8.5h6.2', '3g': 'M3.5 6.5h6l-3.5 4.2c5 .2 4.7 7 .2 7-1.5 0-2.5-.7-3-1.7', '4g': 'M8 17.5v-11L3 14.25h6.75', '5g': 'M9.25 6.5H4.25l-.5 5c1.3-1 6-1.1 6 2.7 0 4-5 4.2-6.5 1.8' }).map(([k, d]) => [`network-cellular-${k}`, [L(d, b, { w: 2.2 }), L('M20.5 8.5a4.25 4.25 0 0 0-7.25 3.25v1a4.25 4.25 0 0 0 7.25 3.25v-3.25h-2.75', n, { w: 2.2 })]])),
    'network-cellular-edge': [L('M16.5 4.5h-8v15h8M8.5 12h7', n, { w: 3 })], 'network-cellular-gprs': [L('M17.5 7.25A6.25 6.25 0 0 0 6 11v2a6.25 6.25 0 0 0 11.5 3.5v-4.25H13', n, { w: 3 })], 'network-cellular-hspa': [L('M6.5 4.5v15M17.5 4.5v15M6.5 12h11', n, { w: 3 })],
    'network-cellular-connected': bars(4), 'network-cellular-acquiring': faint(bars(4)), 'network-cellular-disabled': off(bars(4)), 'network-cellular-hardware-disabled': off(bars(4)),
    'network-cellular-no-route': alert(bars(3)), 'network-cellular-offline': gone(faint(bars(4))),
    'network-cellular-signal-none': bars(0), 'network-cellular-signal-weak': bars(1), 'network-cellular-signal-ok': bars(2), 'network-cellular-signal-good': bars(3), 'network-cellular-signal-excellent': bars(4),
    'network-error': failed(satellite), 'network-idle': satellite, 'network-no-route': alert(satellite), 'network-offline': gone(faint(satellite)),
    'network-receive': downArrow, 'network-transmit': upArrow, 'network-transmit-receive': network2,
    'network-vpn': vpn, 'network-vpn-acquiring': busy(faint(vpn)), 'network-vpn-disabled': off(vpn), 'network-vpn-disconnected': gone(faint(vpn)), 'network-vpn-no-route': alert(vpn),
    'network-wired-acquiring': busy(faint(wired)), 'network-wired-disconnected': gone(faint(wired)), 'network-wired-no-route': alert(wired),
    'network-wireless-connected': wifi(3), 'network-wireless-acquiring': faint(wifi(3)), 'network-wireless-disabled': off(wifi(3)), 'network-wireless-hardware-disabled': off(wifi(3)),
    'network-wireless-encrypted': s('lock'), 'network-wireless-no-route': alert(wifi(3)), 'network-wireless-offline': gone(faint(wifi(3))),
    'network-wireless-hotspot': [L(`${bow(12, 11, 9, 52, 0)}${bow(12, 11, 9, 52, 180)}${bow(12, 11, 5, 50, 0)}${bow(12, 11, 5, 50, 180)}`, b, { w: 2.3 }), P(ci(12, 11, 2.2), n, { g: 1 }), L('M12 11v9.5', n, { w: 2.3, g: 1 })],
    'network-wireless-signal-none': wifi(-1), 'network-wireless-signal-weak': wifi(0), 'network-wireless-signal-ok': wifi(1), 'network-wireless-signal-good': wifi(2), 'network-wireless-signal-excellent': wifi(3),
    'night-light': [P(MOON, n)], 'night-light-disabled': off([P(MOON)]),
    starred: STAR, 'non-starred': [L(starAt(12, 12.75, 9.3), n, { w: 2.2 })], 'semi-starred': [L(starAt(12, 12.75, 9.3), b, { w: 2.2, g: 1 }), P('M12 4v13.8l-5 2.6 1-5.6-4-4 5.5-.8z', n, { g: 1 })],
    'notifications-disabled': off(bell),
    'orientation-landscape': landscape(16.5), 'orientation-landscape-inverse': landscape(7.5),
    'orientation-portrait-left': [P(rr(6, 2, 12, 20, 3)), hole(rr(8.3, 5, 7.4, 14, 1)), L('M12 15.5V9M9.75 11L12 8.75 14.25 11', n, { w: 1.5, flush: true })], 'orientation-portrait-right': [P(rr(6, 2, 12, 20, 3)), hole(rr(8.3, 5, 7.4, 14, 1)), L('M12 8.5V15M9.75 13L12 15.25 14.25 13', n, { w: 1.5, flush: true })],
    'power-profile-balanced': [L('M4.7 18.5a9.2 9.2 0 1 1 14.6 0', b, { w: 2.9 }), P(ci(12, 14, 2.7), n, { g: 1 }), L('M12 14V7.5', n, { w: 2.4, g: 1 })],
    'power-profile-performance': s('speed'), 'power-profile-power-saver': [P('M20.3 3.1c1.5 8.5-.6 15.9-8.3 16.4-2.2.1-4-.5-5.4-1.6C3 14.5 4.3 9 9 7c3.5-1.5 7.5-1 10-3.7.4-.5 1.2-.8 1.3-.2z', n), L('M3.5 21.25c1-4 4.25-7 9-8.25', b, { w: 2.3 })],
    'printer-error': failed(printer.slice(0, 2)), 'printer-printing': printer, 'printer-warning': alert(printer.slice(0, 2)),
    'rotation-allowed': s('rotate-view'), 'rotation-locked': locked([L('M20 12.5a8 8 0 1 1-2.6-6.4', b, { w: 2.8 }), L('M20.5 2.75v6h-6', b, { w: 2.8 })]),
    'screen-shared': [P(rr(2.25, 3, 19.5, 13.5, 3)), L('M12 13V7.5M9.25 9.5L12 6.75l2.75 2.75', n, { w: 2 }), L('M7.5 20.25h9', b, { w: 2.6 })],
    'security-high': s('shield-check'), 'security-medium': s('shield').map((p, i) => ({ ...p, dim: i === 1 })), 'security-low': [P(shield), L('M12 7v5.5', n, { w: 2.6, state: 'warning' }), P(ci(12, 16.5, 1.55), n, { state: 'warning' })],
    'software-update-available': s('download'), 'software-update-urgent': alert(s('download')),
    'system-lock-screen': s('lock'),
    'task-due': alert(s('check-square').slice(0, 1)), 'task-past-due': failed(s('check-square').slice(0, 1)),
    'thunderbolt-acquiring': busy([P(BOLT, b)]),
    'touch-disabled': off([P(rr(3, 3, 18, 18, 4)), hole(ci(12, 12, 4))]), 'touchpad-disabled': off(touchpad),
    'user-available': [P(ci(12, 12, 9.75), n, { state: 'success' }), H('M7.4 12.4l3.2 3.2 6-6.6', { w: 2.4, node: true })],
    'user-away': [P(ci(12, 12, 9.75), n, { state: 'warning' }), H('M12 6.75V12l3.4 2.3', { w: 2.2, node: true })],
    'user-busy': [P(ci(12, 12, 9.75), n, { state: 'error' }), H('M7.5 12h9', { w: 2.6, node: true })],
    'user-idle': [P(MOON, n)], 'user-invisible': [L(ci(12, 12, 8.25), n, { w: 2.9 })], 'user-offline': [L(ci(12, 12, 8.25), n, { w: 2.9, dim: true })],
    'user-not-tracked': off(person), 'user-status-pending': [L(ci(12, 12, 8.25), n, { w: 2.9, dash: [4, 4.64] })],
    'user-trash-full': [P('M4.75 10h14.5l-.85 9.2A2.8 2.8 0 0 1 15.6 21.75H8.4a2.8 2.8 0 0 1-2.8-2.55z'), H('M9.75 13.25l.25 4.75M14.25 13.25L14 18', { w: 1.6 }), P(ci(7, 6.25, 2.25) + ci(16.9, 6, 2.5), n), P(ci(11.9, 4.6, 3), n)],
    'weather-clear': s('sun'), 'weather-clear-night': [P(MOON, n)],
    'weather-few-clouds': [...sunSmall(15.25, 8.25, 4), P(CLOUD)], 'weather-few-clouds-night': [P('M13.6 2.2a7.6 7.6 0 0 0 8.2 10.4c.9-.1 1.3.8.8 1.4a8.9 8.9 0 1 1-10.4-12.6c.9-.2 1.7.1 1.4.8z', n), P(CLOUD)],
    'weather-overcast': s('cloud').slice(0, 1).concat(P('M13 6.25a5 5 0 0 1 9 3 4.5 4.5 0 0 1-.8 2.6L17.5 9.5a8 8 0 0 0-4.5-3.25z', n)),
    'weather-fog': [P(HIGH), L('M4 17.25h16M7 21.5h10', n, { w: 2.2 })],
    'weather-showers': [P(HIGH), L('M7.75 17.25l-1.5 4M12.75 17.25l-1.5 4M17.75 17.25l-1.5 4', n, { w: 2.1 })],
    'weather-showers-scattered': [P(HIGH), L('M9.75 17.25l-1.5 4M15.75 17.25l-1.5 4', n, { w: 2.1 })],
    'weather-snow': [P(HIGH), P(ci(6.5, 17.5, 1.45) + ci(12, 17.5, 1.45) + ci(17.5, 17.5, 1.45) + ci(9.25, 21.25, 1.45) + ci(14.75, 21.25, 1.45), n)],
    'weather-storm': [P(HIGH), P('M13.2 13.2l-4.3 4.7c-.4.5-.1 1.2.5 1.2h1.9l-.9 3.3c-.2.7.7 1.1 1.2.6l4.2-4.8c.4-.5.1-1.2-.5-1.2h-1.9l1-3.2c.2-.7-.7-1.1-1.2-.6z', n)],
    'weather-severe-alert': s('warning'),
    'weather-tornado': [L('M3.5 4h17M6 8.5h13', b, { w: 2.6 }), L('M9 13h8M11 17.25h4M12.5 21.25h.01', n, { w: 2.6 })],
    'weather-windy': [L('M2.75 9h11.5a3 3 0 1 0-3-3', b, { w: 2.5 }), L('M2.75 14h15.5a3.25 3.25 0 1 1-3.25 3.25', n, { w: 2.5 })],
  },
  devices: {
    'ac-adapter': [L('M8.5 2.75v4.5M15.5 2.75v4.5', b, { w: 2.5 }), P(r4(4.75, 7.25, 14.5, 8.75, 1.5, 1.5, 6, 6), n), L('M12 16v5.5', n, { w: 2.6, g: 1 })],
    'audio-card': [P(rr(2.25, 5, 19.5, 12.5, 2.5)), hole(ci(15.5, 11.25, 3)), H('M6 9h4M6 13.25h2.5', { w: 1.7 }), L('M6 20.75h12', n, { w: 2.4 })],
    'audio-headphones': s('headphones'), 'audio-headset': [...s('headphones'), L('M19 21.25c0 1-1.5 1.5-4 1.5h-2', b, { w: 1.9, g: 0 })],
    'audio-input-microphone': s('microphone'),
    'audio-speakers': [P(rr(4.5, 1.75, 15, 20.5, 3.25)), hole(ci(12, 14.5, 4.9)), P(ci(12, 14.5, 2.9), n, { flush: true }), hole(ci(12, 5.9, 1.7))],
    'auth-face': [L('M7.5 3H5.75A2.75 2.75 0 0 0 3 5.75V7.5M16.5 3h1.75A2.75 2.75 0 0 1 21 5.75V7.5M7.5 21H5.75A2.75 2.75 0 0 1 3 18.25V16.5M16.5 21h1.75A2.75 2.75 0 0 0 21 18.25V16.5', b, { w: 2.5 }), L('M8.75 9v1.5M15.25 9v1.5M8.5 14.75a4.75 4.75 0 0 0 7 0', n, { w: 2.2 })],
    'auth-fingerprint': [L('M5 17.5c.7-1.5 1-3.2 1-5.5a6 6 0 0 1 12 0c0 2.3-.1 4.5-.6 6.5M4.25 7.5A9 9 0 0 1 19.75 7.5', b, { w: 2.2 }), L('M12 11.5c.2 4-.6 7-2.2 9.75M14.3 17.5c-.2 1.5-.6 2.8-1.1 4', n, { w: 2.2 })],
    'auth-sim': simCard, 'auth-smartcard': [P(rr(1.75, 4.5, 20.5, 15, 3)), hole(rr(4.5, 9, 6, 5.5, 1.2)), H('M13.5 15.75h5', { w: 1.7 })],
    battery: s('battery'), bluetooth,
    'camera-photo': camera, 'camera-video': s('video-camera'),
    'camera-web': [P(ci(12, 9.75, 8)), hole(ci(12, 9.75, 4.8)), P(ci(12, 9.75, 2.8), n, { flush: true }), L('M7 21.25h10', b, { w: 2.4 })],
    'colorimeter-colorhug': s('color-sampler'),
    computer: screen, 'computer-apple-ipad': tablet, tablet, pda: phone, phone, 'phone-apple-iphone': phone,
    'phone-old': [P('M4 9.5C4 5.5 7.5 3.5 12 3.5s8 2 8 6v.5a1.5 1.5 0 0 1-1.5 1.5h-2A1.5 1.5 0 0 1 15 10V8.9a12 12 0 0 0-6 0V10a1.5 1.5 0 0 1-1.5 1.5h-2A1.5 1.5 0 0 1 4 10z', n), P('M9.5 10.5h5l4.9 7.3a1.8 1.8 0 0 1-1.5 2.7H6.1a1.8 1.8 0 0 1-1.5-2.7z'), hole(ci(12, 15.75, 2.1))],
    'display-projector': [P(rr(1.75, 7, 20.5, 10.5, 3)), hole(ci(15.75, 12.25, 3)), H('M5.5 10.5h4M5.5 14h2.5', { w: 1.6 }), L('M6 20.5h2M16 20.5h2', n, { w: 2.4 })],
    'drive-harddisk': s('drive'), 'drive-harddisk-system': driveWith(H(ci(17.5, 16.25, 1.4), { solid: true }), H('M5.75 16.25h4', { w: 1.7 })),
    'drive-harddisk-ieee1394': s('drive'), 'drive-harddisk-usb': driveWith(P(ci(17.5, 16.25, 1.4), n), H('M5.75 16.25h.01M9 16.25h.01', { w: 1.9 })),
    'drive-harddisk-solidstate': [P(rr(4, 2.25, 16, 19.5, 3)), H('M8 6.5h8M8 10.25h5', { w: 1.7 }), P(rr(7, 14.5, 10, 4.75, 1.2), n)],
    'drive-multidisk': [P(rr(3, 2.25, 18, 5.5, 1.7)), P(rr(3, 9.25, 18, 5.5, 1.7)), P(rr(3, 16.25, 18, 5.5, 1.7), n), hole(ci(17.25, 5, 1.1) + ci(17.25, 12, 1.1) + ci(17.25, 19, 1.1))],
    'drive-optical': optDrive, 'drive-removable-media': stick(),
    'input-dialpad': [P([5, 12, 19].flatMap((x) => [4, 10, 16].map((y) => ci(x, y, 2.2))).join('')), P(ci(12, 21.25, 2.2), n)],
    'input-gaming': gamepad, 'input-keyboard': s('keyboard'), 'input-mouse': mouse, 'input-touchpad': touchpad,
    'input-tablet': [P(rr(2, 5, 17, 15.5, 3)), hole(rr(4.5, 7.5, 12, 10.5, 1)), L('M21 3.25l-8.5 9.75-1 2.25', n, { w: 2.5 })],
    'media-flash': cardCut, 'media-floppy': s('save'), 'media-removable': stick(), 'media-zip': s('archive'),
    'media-optical': optical, 'media-optical-cd': optical, 'media-optical-dvd': optical, 'media-optical-bd': optical,
    'media-optical-cd-audio': [P(ci(12, 12, 9.75)), hole(ci(12, 12, 1.9)), P(rr(14, 14, 8.5, 8, 2), n), H('M17.25 19.75v-3l2.75-.7v3', { w: 1.3, node: true })],
    'media-tape': [P(rr(1.75, 4.5, 20.5, 15, 3)), hole(ci(8, 12, 2.5) + ci(16, 12, 2.5)), H('M8.5 16.75h7', { w: 1.5 })],
    modem: [P(rr(2, 12.5, 20, 8, 2.5)), H('M6 16.5h.01M9.5 16.5h.01', { w: 2 }), L(`${bow(17, 11, 4, 45)}${bow(17, 11, 8, 45)}`, n, { w: 2.2 })],
    'multimedia-player': [P(rr(5, 1.75, 14, 20.5, 3)), hole(rr(7.3, 4.2, 9.4, 6, .9)), hole(ci(12, 16, 3.6)), P(ci(12, 16, 1.7), n, { flush: true })],
    'multimedia-player-apple-ipod-touch': phone,
    'network-cellular': bars(4), 'network-wired': wired, 'network-wireless': wifi(3),
    printer, 'printer-network': [...printer.slice(0, 2), P(ci(18, 18, 4.8), n), H('M13 18h10M18 13c-2.5 3-2.5 7 0 10M18 13c2.5 3 2.5 7 0 10', { w: 1, node: true })],
    scanner: [L('M4.5 9.5L18.5 4', n, { w: 2.7 }), P(rr(2, 12.25, 20, 8.25, 2.5)), H('M6 16.5h7', { w: 1.7 }), hole(ci(18, 16.5, 1.15))],
    thunderbolt: [P(BOLT, n)],
    tv: [P(rr(1.75, 6.5, 20.5, 14, 3)), hole(rr(4.2, 9, 15.6, 9, 1)), L('M8 2.5l4 4 4-4', n, { w: 2.2 })],
    'uninterruptible-power-supply': [P(rr(4, 2, 16, 20, 3)), P(BOLT, n)],
    'video-display': screen, 'video-single-display': screen,
    'video-joined-displays': [P(rr(1.25, 5.5, 10, 9.5, 2)), P(rr(12.75, 5.5, 10, 9.5, 2), n), L('M4 18.75h4.5M15.5 18.75H20', b, { w: 2.3 })],
  },
  places: {
    folder: s('folder'),
    'folder-documents': folder(H('M7.5 13.5h9M7.5 17h5', { w: 1.7, node: true })),
    'folder-download': folder(H('M12 12.25v5.5M9.25 15.25L12 18l2.75-2.75', { w: 1.7, node: true })),
    'folder-music': folder(H('M10.5 17v-4.25l5-1.1v4.2', { w: 1.5, node: true }), H(ci(9.5, 17.1, 1.6) + ci(14.5, 16, 1.6), { solid: true, node: true })),
    'folder-pictures': folder(H('M6.5 18l3.7-4 2.6 2.7 1.7-1.7 3 3z', { solid: true, node: true }), H(ci(15.75, 13, 1.25), { solid: true, node: true })),
    'folder-projects': folder(H('M9.75 12.75L7.25 15.25l2.5 2.5M14.25 12.75l2.5 2.5-2.5 2.5', { w: 1.7, node: true })),
    'folder-publicshare': folder(H(ci(12, 13, 1.7) + 'M8.5 18.5a3.5 3.5 0 0 1 7 0z', { solid: true, node: true })),
    'folder-remote': folder(H('M8.5 18a2.2 2.2 0 0 1-.2-4.4 3.4 3.4 0 0 1 6.6.3 2.05 2.05 0 0 1 .2 4.1z', { solid: true, node: true })),
    'folder-saved-search': folder(H(ci(11.25, 14.3, 2.3), { w: 1.6, node: true }), H('M13.2 16.2l1.9 1.9', { w: 1.7, node: true })),
    'folder-templates': folder(H('M8 13h8v5H8zM11.5 13v5', { w: 1.4, node: true })),
    'folder-videos': folder(H(rp([[10, 12, .8], [15.5, 15.25, .8], [10, 18.5, .8]]), { solid: true, node: true })),
    'folder-drag-accept': s('open'),
    'network-server': [P(rr(2.5, 2.75, 19, 8.5, 2.5)), P(rr(2.5, 12.75, 19, 8.5, 2.5), n), hole(ci(6.5, 7, 1.2) + ci(6.5, 17, 1.2)), H('M12.5 7h5M12.5 17h5', { w: 1.7 })],
    'network-workgroup': satellite,
    'start-here': [P('M3 5.5c0-1.7 2-2.6 3.3-1.5L21 16.5v2c0 1.7-2 2.6-3.3 1.5L3 7.5z', n), P('M3 10.5l4.5 3.8V20A1.5 1.5 0 0 1 6 21.5H4.5A1.5 1.5 0 0 1 3 20zM21 13.5l-4.5-3.8V4A1.5 1.5 0 0 1 18 2.5h1.5A1.5 1.5 0 0 1 21 4z')],
    'user-bookmarks': s('bookmark'), 'user-desktop': [P(rr(2.25, 3, 19.5, 13.5, 3)), P(rr(5, 11.3, 14, 3, .9), n, { flush: true }), H(rr(4.5, 5.5, 15, 9.3, 1), { solid: true }), L('M7.5 20.25h9', b, { w: 2.6 })],
    'user-home': s('home'), 'user-trash': s('delete'),
  },
  mimetypes: {
    'application-certificate': [P(rr(2, 3, 20, 14, 3)), H('M5.5 7.5h8M5.5 11.5h4.5', { w: 1.7 }), P(ci(16.75, 13.5, 3.6), n, { g: 1 }), P('M14.5 15h4.5v6.5l-2.25-1.5-2.25 1.5z', n, { g: 1 })],
    'application-rss+xml': [L('M4 4.25A15.75 15.75 0 0 1 19.75 20M4 11a9 9 0 0 1 9 9', b, { w: 2.9 }), P(ci(5.75, 18.25, 2.5), n)],
    'application-x-addon': puzzle, 'org.gnome.Extensions': puzzle, 'org.gnome.Shell.Extensions': puzzle,
    'application-x-appliance': s('cube'),
    'application-x-executable': gear,
    'application-x-firmware': [L('M8 2v20M12 2v20M16 2v20M2 8h20M2 12h20M2 16h20', b, { w: 1.7 }), P(rr(5, 5, 14, 14, 2.5), b, { g: 1 }), hole(rr(8, 8, 8, 8, 1.2)), P(rr(9.5, 9.5, 5, 5, .8), n, { flush: true })],
    'application-x-sharedlib': s('library'),
    'audio-x-generic': s('music'), 'font-x-generic': s('text'), 'image-x-generic': s('image'), 'inode-directory': s('folder'), 'package-x-generic': s('package'),
    'text-x-generic': s('file-text'), 'video-x-generic': s('film'),
    'x-office-address-book': [P(rr(3.5, 2, 15, 20, 3)), hole(ci(11, 9.25, 2.5) + 'M6.75 16.5a4.25 4.25 0 0 1 8.5 0z'), L('M21.2 5v2.5M21.2 10.75v2.5M21.2 16.5V19', n, { w: 2 })],
    'x-office-calendar': s('calendar'), 'x-office-document': s('file-text'), 'x-office-drawing': s('shapes'), 'x-office-presentation': s('slide'), 'x-office-spreadsheet': s('table'),
  },
  categories: {
    'applications-engineering': s('ruler'), 'applications-games': gamepad, 'applications-graphics': s('palette'), 'applications-multimedia': s('film'),
    'applications-science': [L('M9 2.75h6M10 3v6L4.4 18.3A2 2 0 0 0 6.1 21.3h11.8a2 2 0 0 0 1.7-3L14 9V3', b, { w: 2.5 }), P('M8.7 14.5h6.6l1.9 3.7a.6.6 0 0 1-.5.8H7.3a.6.6 0 0 1-.5-.8z', n)],
    'applications-system': gear, 'applications-utilities': TOOLS,
    'emoji-activities': [P(ci(12, 12, 9.75), n), H('M12 2c2 3 2 17 0 20M2 12c3-2 17-2 20 0M4.75 5c4 2 4 12 0 14M19.25 5c-4 2-4 12 0 14', { w: 1.4 })],
    'emoji-body': [P(ci(12, 4.75, 3)), P('M5 9.5h14a1.7 1.7 0 0 1 0 3.4h-3V20a1.7 1.7 0 0 1-3.3.5L12 17l-.7 3.5A1.7 1.7 0 0 1 8 20v-7.1H5a1.7 1.7 0 0 1 0-3.4z', n)],
    'emoji-flags': s('flag'), 'emoji-food': [P('M4 3h14.5A3.5 3.5 0 0 1 22 6.5v2a3.5 3.5 0 0 1-3.5 3.5H17v1.5a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V4a1 1 0 0 1 1-1z'), hole('M17 5.5h1.5a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H17z'), L('M3.5 21h13', n, { w: 2.5 })],
    'emoji-nature': [P('M20.3 3.1c1.5 8.5-.6 15.9-8.3 16.4-2.2.1-4-.5-5.4-1.6C3 14.5 4.3 9 9 7c3.5-1.5 7.5-1 10-3.7.4-.5 1.2-.8 1.3-.2z', n), L('M3.5 21.25c1-4 4.25-7 9-8.25', b, { w: 2.3 })],
    'emoji-objects': s('bulb'), 'emoji-people': s('smile'), 'emoji-recent': s('clock'), 'emoji-symbols': s('heart'),
    'emoji-travel': [P('M7 5h10c1 0 1.9.6 2.3 1.5L21 10.5a3 3 0 0 1 1 2.2V17a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 17v-4.3a3 3 0 0 1 1-2.2l1.7-4C5.1 5.6 6 5 7 5z'), hole('M7.5 7.5h9l1.2 3H6.3z' + ci(6.25, 14.5, 1.3) + ci(17.75, 14.5, 1.3)), L('M5.5 20.75h1.5M17 20.75h1.5', n, { w: 2.3 })],
    'preferences-other': TOOLS, 'preferences-system': gear, 'system-help': s('help'),
  },
  emblems: {
    'emblem-default': s('success'), 'emblem-documents': s('file-text'), 'emblem-favorite': emblemHeart, 'emblem-important': [P(ci(12, 12, 9.75)), L('M12 6.75v6', n, { w: 2.8, g: 1 }), P(ci(12, 17, 1.65), n, { g: 1 })],
    'emblem-music': s('music'), 'emblem-ok': [L('M4 12.75l5.5 5.5L20.25 6.5', n, { w: 3.3 })], 'emblem-photos': s('image'), 'emblem-shared': share3, 'emblem-synchronizing': s('repeat'), 'emblem-system': gear, 'emblem-videos': s('film'),
  },
  emotes: Object.fromEntries(Object.entries({
    'emote-love': s('heart'),
    'face-angel': [L('M7.5 2.75h9', b, { w: 2.2 }), P(ci(12, 14, 8), n), H('M8.25 13h1.5M14.25 13h1.5M8.5 16.75a4.7 4.7 0 0 0 7 0', { w: 1.7, node: true })],
    'face-angry': face(EYES, H('M6.75 7l3.25 1.5M17.25 7L14 8.5M8.25 17a5.3 5.3 0 0 1 7.5 0', { w: 1.7 })),
    'face-confused': face(EYES, H('M8.5 16.75c2-.3 4.5-.8 6.75-2', { w: 1.8 })),
    'face-cool': face(H('M5 9h14M6 9.5a2.5 2.5 0 0 0 5 0M13 9.5a2.5 2.5 0 0 0 5 0', { w: 1.7 }), hole('M6 9h5a2.5 2.5 0 0 1-5 0zM13 9h5a2.5 2.5 0 0 1-5 0z'), H('M8.25 15.25a5.3 5.3 0 0 0 7.5 0', { w: 1.8 })),
    'face-crying': face(EYES, H('M8.5 17.25a5 5 0 0 1 7 0M7.5 12.5v4', { w: 1.8 })),
    'face-devilish': [P('M4 2.25c2 .2 3.5 1 4.5 2a10 10 0 0 1 7 0c1-1 2.5-1.8 4.5-2-.3 2 0 3.5 0 5.5A9.2 9.2 0 1 1 4 7.75c0-2 .3-3.5 0-5.5z', n), H(ci(8.75, 11.3, 1.3) + ci(15.25, 11.3, 1.3), { solid: true }), H('M8.25 15.5a5.3 5.3 0 0 0 7.5 0', { w: 1.8 })],
    'face-embarrassed': face(EYES, H('M9 15.75h6M5.75 13.25h1.5M16.75 13.25h1.5', { w: 1.7 })),
    'face-glasses': face(H(ci(8.25, 10, 2.3) + ci(15.75, 10, 2.3) + 'M10.55 10h2.9', { w: 1.4 }), H('M8.5 16a5 5 0 0 0 7 0', { w: 1.8 })),
    'face-kiss': face(EYES, hole('M12 18l-2.2-2.2a1.3 1.3 0 0 1 2.2-1.3 1.3 1.3 0 0 1 2.2 1.3z')),
    'face-laugh': face(H('M6.75 10.5l1.7-1.7 1.7 1.7M13.85 10.5l1.7-1.7 1.7 1.7', { w: 1.6 }), hole('M7 13.5h10a5 5 0 0 1-10 0z')),
    'face-monkey': [P(ci(4.4, 11, 3.3) + ci(19.6, 11, 3.3)), P(ci(12, 12, 7.4), n), H(ci(9.25, 10.25, 1.25) + ci(14.75, 10.25, 1.25), { solid: true }), H('M8.75 15a4.7 4.7 0 0 0 6.5 0', { w: 1.7 })],
    'face-plain': face(EYES, H('M8.5 15.75h7', { w: 1.8 })),
    'face-raspberry': face(EYES, H('M7.75 14.5h8.5', { w: 1.7 }), hole('M12.25 14.5h3.5v2.25a1.75 1.75 0 0 1-3.5 0z')),
    'face-sad': face(EYES, H('M8.25 17a5.3 5.3 0 0 1 7.5 0', { w: 1.8 })),
    'face-shutmouth': face(EYES, H('M9.75 14l4.5 3.5M14.25 14l-4.5 3.5', { w: 1.7 })),
    'face-sick': face(H('M6.75 8.75l3 2-3 1.5M17.25 8.75l-3 2 3 1.5', { w: 1.5 }), H('M7.75 16.25l1.7-1 1.7 1 1.7-1 1.7 1 1.7-1', { w: 1.6 })),
    'face-smile': face(EYES, H('M8 14.5a5.3 5.3 0 0 0 8 0', { w: 1.9 })),
    'face-smile-big': face(EYES, hole('M7 13.25h10a5 5 0 0 1-10 0z')),
    'face-smirk': face(EYES, H('M9.5 16.25c2.5.3 5-.3 6.25-2', { w: 1.8 })),
    'face-surprise': face(EYES, hole(ci(12, 15.75, 2.3))),
    'face-tired': face(H('M6.75 10h3.3M13.95 10h3.3M8.5 16.75a5 5 0 0 1 7 0', { w: 1.7 })),
    'face-uncertain': face(EYES, H('M8.5 15.25c1.2-1 2.3 1 3.5 0s2.3 1 3.5 0', { w: 1.7 })),
    'face-wink': face(hole(ci(8.5, 9.8, 1.5)), H('M13.75 10h3.5M8 14.5a5.3 5.3 0 0 0 8 0', { w: 1.8 })),
    'face-worried': face(EYES, H('M6.75 7.5l2.75-1M17.25 7.5l-2.75-1M9 16.75a4.5 4.5 0 0 1 6 0', { w: 1.6 })),
    'face-yawn': face(H('M6.75 9.5h3.3M13.95 9.5h3.3', { w: 1.7 }), hole(ci(12, 15.25, 2.9))),
  })),
  legacy: {
    'accessories-calculator': s('calculator'), 'accessories-character-map': s('symbol'), 'accessories-dictionary': s('book'), 'accessories-text-editor': s('file-text'), 'text-editor': s('file-text'),
    'applets-screenshooter': [L('M7.5 3H5.75A2.75 2.75 0 0 0 3 5.75V7.5M16.5 3h1.75A2.75 2.75 0 0 1 21 5.75V7.5M7.5 21H5.75A2.75 2.75 0 0 1 3 18.25V16.5M16.5 21h1.75A2.75 2.75 0 0 0 21 18.25V16.5', b, { w: 2.5 }), P(ci(12, 12, 4), n)],
    'battery-empty': battery(0), 'battery-empty-charging': charging(0), 'battery-caution-charging': charging(10), 'battery-low-charging': charging(20), 'battery-good': battery(70), 'battery-good-charging': charging(70), 'battery-full': battery(100), 'battery-full-charging': charging(100), 'battery-full-charged': charging(100),
    'gnome-power-manager': s('battery'), 'goa-panel': [L(ci(12, 12, 3.9), n, { w: 2.3, g: 1 }), L('M15.9 8.25v4.9a2.45 2.45 0 0 0 4.9 0V12a8.8 8.8 0 1 0-3.7 7.2', b, { w: 2.3, g: 1 })], 'help-browser': s('help'), 'help-contents': s('book'), 'help-faq': s('help'), 'multimedia-volume-control': volume(2),
    'preferences-color': s('palette'), 'preferences-desktop-accessibility': s('accessibility'), 'preferences-desktop-appearance': s('appearance'), 'preferences-desktop-apps': grid9, 'preferences-desktop-display': screen, 'preferences-desktop-font': s('text'),
    'preferences-desktop-keyboard': s('keyboard'), 'preferences-desktop-keyboard-shortcuts': s('keyboard'), 'preferences-desktop-locale': s('globe'), 'preferences-desktop-multitasking': s('switch-windows'),
    'preferences-desktop-remote-desktop': [P(rr(2.25, 3, 19.5, 13.5, 3)), H('M9.5 6.75l-3 3 3 3M14.5 6.75l3 3-3 3', { w: 2 }), L('M7.5 20.25h9', n, { w: 2.6 })],
    'preferences-desktop-screensaver': s('moon'), 'preferences-desktop-wallpaper': s('image'),
    'preferences-system-details': s('info'), 'preferences-system-devices': [P(rr(3, 2.5, 11, 19, 2.5)), hole(ci(8.5, 15, 3)), H('M6.25 6.5h4.5', { w: 1.6 }), P(rr(15.5, 9, 5.5, 12.5, 2.75), n), H('M18.25 11.25v2', { w: 1.3, node: true })],
    'preferences-system-network': satellite, 'preferences-system-network-proxy': s('proxy'), 'preferences-system-notifications': bell, 'preferences-system-parental-controls': s('users'),
    'preferences-system-privacy': [P('M9 11V5.5a1.3 1.3 0 0 1 2.6 0V11h.6V3.3a1.3 1.3 0 0 1 2.6 0V11h.6V5a1.3 1.3 0 0 1 2.6 0v9.5a7 7 0 0 1-7 7c-3 0-4.7-1.3-6-3.7l-2.7-4.9a1.4 1.4 0 0 1 2.3-1.5L6.4 14V7.5a1.3 1.3 0 0 1 2.6 0z', n)],
    'preferences-system-search': s('search'), 'preferences-system-sharing': share3, 'preferences-system-time': s('clock'),
    'system-file-manager': s('folder'), 'system-software-install': [P('M4.7 8.25h14.6l1.2 10.5a2.7 2.7 0 0 1-2.7 3H6.2a2.7 2.7 0 0 1-2.7-3z', b, { g: 1 }), L('M8.25 9V6.25a3.75 3.75 0 0 1 7.5 0V9', n, { w: 2.2, g: 1 }), H('M8.75 12.75a3.25 3.25 0 0 0 6.5 0', { w: 1.7 })],
    'system-users': s('users'), 'user-info': s('user'), 'utilities-terminal': s('terminal'), 'web-browser': s('globe'),
  },
};
