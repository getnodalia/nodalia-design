import test from 'node:test';
import assert from 'node:assert/strict';
import { APPS, app } from '../desktop/apps.mjs';
import { files as symbolicFiles } from '../desktop/build.mjs';
import { files as colorFiles } from '../desktop/color.mjs';

const symbolic = symbolicFiles();
const color = colorFiles();

test('every desktop icon is a drawing with finite numbers', () => {
  for (const [path, svg] of [...symbolic, ...color, ...Object.keys(APPS).map((name) => [name, app(name)])]) {
    assert.match(svg, /<svg [^>]*viewBox="0 0 \d+ \d+"/, path);
    assert.match(svg, /<(path|rect|circle)\b/, `${path} is empty`);
    assert.doesNotMatch(svg, /NaN|Infinity|undefined/, path);
  }
});

test('no two desktop files share a path', () => {
  for (const files of [symbolic, color]) assert.equal(new Set(files.map(([path]) => path)).size, files.length);
});

test('symbolic icons carry one ink and the classes the desktop recolours', () => {
  for (const [path, svg] of symbolic) {
    assert.deepEqual([...new Set(svg.match(/fill="#[^"]+"/g))], ['fill="#1d212d"'], path);
    for (const [, name] of svg.matchAll(/class="([^"]*)"/g)) assert.ok(['error', 'warning', 'success'].includes(name), `${path}: ${name}`);
  }
});

test('a mirrored icon has the one it mirrors, and differs from it', () => {
  const drawn = new Map(symbolic);
  const mirrored = symbolic.filter(([path]) => path.endsWith('-symbolic-rtl.svg'));
  assert.ok(mirrored.length > 0);
  for (const [path, svg] of mirrored) {
    const plain = drawn.get(path.replace('-rtl.svg', '.svg'));
    assert.ok(plain, path);
    assert.notEqual(svg, plain, path);
  }
});

test('the names a file manager asks for are there', () => {
  const names = new Set([...symbolic, ...color].map(([path]) => path));
  for (const name of ['places/folder.svg', 'places/user-home.svg', 'mimetypes/application-pdf.svg', 'mimetypes/model-stl.svg', 'actions/open-menu-symbolic.svg', 'places/user-trash-symbolic.svg'])
    assert.ok(names.has(name), name);
});
