import { test } from 'node:test';
import assert from 'node:assert/strict';
import { render, svg } from '../drafting/build.mjs';
import { ROLES } from '../drafting/kit.mjs';

const icons = render();

test('drafting icons are kebab-case, unique, grouped and sorted', () => {
  assert.ok(icons.length >= 110);
  const names = icons.map((i) => i.name);
  assert.deepEqual(names, [...new Set(names)].sort());
  for (const { name, group } of icons) {
    assert.match(name, /^[a-z0-9]+(-[a-z0-9]+)*$/);
    assert.match(group, /^[a-z]+$/);
  }
});

test('every part is absolute M L C A Z data in a role, for both sizes', () => {
  for (const { name, parts, small } of icons) {
    for (const drawing of [parts, small]) {
      assert.ok(drawing.length > 0, name);
      for (const { d, fill, stroke, width } of drawing) {
        assert.match(d, /^M[MLCAZ0-9 .-]*$/, `${name}: ${d}`);
        assert.ok(fill || stroke, name);
        for (const role of [fill, stroke]) assert.ok(!role || role in ROLES, `${name}: ${role}`);
        assert.ok(Number.isFinite(width), name);
      }
    }
  }
});

test('an icon says what it does in colour, so none is ink alone', () => {
  for (const { name, parts } of icons) {
    const used = new Set(parts.flatMap(({ fill, stroke }) => [fill, stroke]).filter(Boolean));
    assert.ok(used.size >= 2, `${name}: ${[...used]}`);
  }
});

test('the SVG of an icon takes the colours of its theme', () => {
  const { parts } = icons.find((i) => i.name === 'line');
  assert.ok(svg(parts).includes(ROLES.made[0]));
  assert.ok(svg(parts, { dark: true }).includes(ROLES.made[1]));
});
