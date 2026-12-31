import { test } from 'node:test';
import assert from 'node:assert/strict';
import { render, svg } from '../drafting/build.mjs';
import { ROLES, absolute } from '../drafting/kit.mjs';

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

test('any path command becomes absolute M L C A Z', () => {
  assert.equal(absolute('M4 4h10v6H4z'), 'M4 4L14 4L14 10L4 10Z');
  assert.equal(absolute('m2 2l3 0 0 3zl1 1'), 'M2 2L5 2L5 5ZL3 3');
  assert.equal(absolute('M0 0c0 2 2 4 4 4s4-2 4-4'), 'M0 0C0 2 2 4 4 4C6 4 8 2 8 0');
  assert.equal(absolute('M1 1a2 2 0 0 1 4 0'), 'M1 1A2 2 0 0 1 5 1');
  assert.equal(absolute('M0 0Q3 3 6 0'), 'M0 0C2 2 4 2 6 0');
  assert.equal(absolute('M5 6A2 2 0 0 0 7 8Z'), 'M5 6A2 2 0 0 0 7 8Z');
});

test('the calculating apps have their own tools', () => {
  for (const [prefix, group, count] of [['flow', 'flow', 25], ['math', 'maths', 17], ['circuit', 'circuit', 10], ['signal', 'blocks', 50]]) {
    const own = icons.filter((i) => i.group === group);
    assert.ok(own.length >= count, `${group}: ${own.length}`);
    assert.ok(own.every((i) => i.name.startsWith(`${prefix}-`)), group);
  }
});
