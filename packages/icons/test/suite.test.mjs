import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ICONS } from '../src/icons.mjs';
import { bake, render, svg } from '../suite/build.mjs';
import { areaOf, face, flatten, stroke, subtract, union } from '../suite/geometry.mjs';
import { DRAWINGS } from '../suite/icons.mjs';
import { H, L, P, SUITES, TINTS, ci, rr } from '../suite/kit.mjs';

const icons = render();
const twice = (ring) => ring.reduce((sum, [x, y], i) => sum + x * ring[(i + 1) % ring.length][1] - ring[(i + 1) % ring.length][0] * y, 0);
/** Outlines run clockwise on screen, holes the other way. */
const clockwise = (ring) => twice(ring) > 0;
const inside = ({ rings }) => rings.reduce((sum, ring) => sum + twice(ring) / 2, 0);

test('suite icons are kebab-case, unique across suites, and sorted', () => {
  assert.ok(icons.length >= 60);
  const names = icons.map((i) => i.name);
  assert.deepEqual(names, [...new Set(names)].sort());
  for (const name of names) assert.match(name, /^[a-z0-9]+(-[a-z0-9]+)*$/);
  assert.deepEqual(Object.keys(DRAWINGS).sort(), Object.keys(SUITES).sort());
});

test('every icon has a node, known colours, and stays inside the box', () => {
  for (const { name, shapes } of icons) {
    assert.ok(shapes.some((s) => s.role === 'node'), name);
    for (const { role, tint, rings } of shapes) {
      assert.ok(tint in TINTS, `${name}: ${tint}`);
      assert.ok(rings.length > 0, `${name}: an empty ${role}`);
      for (const [x, y] of rings.flat()) assert.ok(x >= 0 && x <= 24 && y >= 0 && y <= 24, `${name}: ${x} ${y}`);
    }
  }
});

test('a tool the functional set also draws keeps its name there', () => {
  const shared = icons.filter(({ name }) => name in ICONS);
  assert.ok(shared.length >= 45, String(shared.length));
});

test('the pieces of an icon never overlap unless they are one group', () => {
  const grouped = new Set(Object.values(DRAWINGS).flatMap((set) => Object.entries(set)).filter(([, pieces]) => pieces.some((p) => p.g !== undefined)).map(([name]) => name));
  for (const { name, shapes } of icons.filter((i) => !grouped.has(i.name))) {
    const solid = shapes.filter((s) => s.role !== 'inlay').map(({ rings }) => {
      const [outlines, holes] = [rings.filter(clockwise), rings.filter((r) => !clockwise(r))];
      return subtract(outlines.map((r) => [r]), holes.map((r) => [[r]]));
    });
    const apart = solid.reduce((sum, s) => sum + areaOf(s), 0);
    assert.ok(Math.abs(apart - areaOf(union(solid))) < 0.4, name);
  }
});

test('a piece opens a joint of 1.5 in what is behind it', () => {
  const [back, front] = bake([P(rr(0, 0, 20, 20, 0)), P(rr(8, 8, 4, 12, 0), 'n')]);
  assert.ok(Math.abs(inside(front) - 48) < 0.1);
  const xs = back.rings.flat().filter(([, y]) => y === 20).map(([x]) => x).sort((a, b) => a - b);
  assert.deepEqual(xs, [0, 6.5, 13.5, 20]);
});

test('pieces of one group touch, and a flush piece opens no joint', () => {
  const back = rr(0, 0, 20, 20, 0);
  for (const options of [{ g: 1 }, { flush: true }]) {
    const [first] = bake([P(back, 'b', { g: 1 }), P(ci(10, 10, 3), 'n', options)]);
    assert.ok(Math.abs(inside(first) - 400) < 0.01);
  }
});

test('a hole cuts what is before it; a node hole only the node; a tinted one is filled in Color', () => {
  const [body, node] = bake([P(rr(0, 0, 10, 10, 0)), P(rr(12, 0, 10, 10, 0), 'n'), H('M2 5h18', { w: 2, node: true })]);
  assert.ok(Math.abs(inside(body) - 100) < 0.01);
  assert.ok(inside(node) < 100 - 12);
  const icon = { suite: 'office', shapes: bake([P(rr(0, 0, 20, 20, 0)), H(ci(6, 6, 2), { solid: true, tint: 'amber' }), P(ci(14, 14, 2), 'n')]) };
  assert.ok(svg(icon).includes(TINTS.amber[0]));
  assert.ok(!svg(icon, { finish: 'node' }).includes(TINTS.amber[0]));
  assert.ok(!svg(icon, { ink: 'currentColor' }).includes('#'));
});

test('path data is read in full, relative commands, arcs and smooth curves included', () => {
  const [square] = flatten('m2 2h4v4h-4z');
  assert.deepEqual(square, { points: [[2, 2], [6, 2], [6, 6], [2, 6]], closed: true });
  assert.deepEqual(flatten('M0 0L1 1M2 2 3 3').map((p) => p.points.length), [2, 2]);
  assert.ok(Math.abs(areaOf(face(ci(12, 12, 5))) - Math.PI * 25) < 0.5);
  assert.ok(Math.abs(areaOf(face('M7 12a5 5 0 1010 0 5 5 0 10-10 0z')) - Math.PI * 25) < 0.5);
  assert.deepEqual(flatten('M0 0C0 4 4 4 4 0S8-4 8 0')[0].points.at(-1), [8, 0]);
  assert.throws(() => flatten('M0 0L1'));
  assert.throws(() => flatten('4 4L1 1'));
});

test('a stroke has round ends, and a dash cuts it', () => {
  const whole = areaOf(stroke('M4 4h10', 2));
  assert.ok(Math.abs(whole - (20 + Math.PI)) < 0.1);
  assert.equal(stroke('M4 4h10', 1, { dash: [1, 2] }).length, 4);
  assert.deepEqual(subtract(face(rr(0, 0, 4, 4, 0)), []), face(rr(0, 0, 4, 4, 0)));
  assert.ok(L('M0 0h1').kind === 'L');
});
