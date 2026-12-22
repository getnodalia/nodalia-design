import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MODES, SOURCE_DIR, loadTokens, resolve, contrast } from '@nodalia/tokens/lib';
import { mapping, colorsScss, metricsScss, allSheets, sassColor, sassShadow, entryColor } from '../scripts/build.mjs';

const tokens = loadTokens(SOURCE_DIR);
const spec = (entry) => (typeof entry === 'string' ? { token: entry } : entry);

test('every mapped shell colour points at an existing colour token', () => {
  for (const group of ['colors', 'hcColors']) {
    for (const [name, entry] of Object.entries(mapping[group])) {
      const { token, mode } = spec(entry);
      assert.equal(tokens.get(token)?.type, 'color', `${name} -> ${token}`);
      if (mode) assert.ok(MODES.includes(mode), `${name}: unknown mode ${mode}`);
    }
  }
});

test('every mapped metric points at a dimension or font weight token, every shadow at a shadow token', () => {
  for (const [name, path] of Object.entries(mapping.metrics)) {
    assert.match(tokens.get(path)?.type ?? '', /^(dimension|fontWeight)$/, `${name} -> ${path}`);
  }
  for (const [name, path] of Object.entries(mapping.shadows)) {
    assert.equal(tokens.get(path)?.type, 'shadow', `${name} -> ${path}`);
  }
});

test('each mode partial carries the shadows of that mode', () => {
  for (const mode of MODES) {
    for (const [name, path] of Object.entries(mapping.shadows)) {
      assert.ok(colorsScss(mode).includes(`$${name}: ${sassShadow(path, mode)};`), `${mode}: ${name}`);
    }
  }
  assert.notEqual(sassShadow('elevation.overlay', 'light'), sassShadow('elevation.overlay', 'dark'));
});

test('each mode partial defines every mapped colour, with the value the token has in that mode', () => {
  for (const mode of MODES) {
    const scss = colorsScss(mode);
    for (const [name, entry] of Object.entries(mapping.colors)) {
      assert.ok(scss.includes(`$${name}: ${entryColor(entry, mode)};`), `${mode}: ${name}`);
    }
  }
});

test('opaque tokens become #rrggbb and translucent ones rgba(), which libsass reads', () => {
  assert.equal(sassColor('#15171E'), '#15171e');
  assert.equal(sassColor('#07080C99'), 'rgba(7, 8, 12, 0.6)');
  assert.equal(sassColor('#EEF0F4', 0.1), 'rgba(238, 240, 244, 0.1)');
  for (const mode of MODES) assert.doesNotMatch(colorsScss(mode), /#[0-9a-f]{8}\b/);
});

test('the shell variables that are dark in every variant do not change with the mode', () => {
  const forced = Object.entries(mapping.colors).filter(([, entry]) => spec(entry).mode === 'dark').map(([name]) => name);
  assert.ok(forced.length >= 6);
  const line = (mode, name) => colorsScss(mode).split('\n').find((l) => l.startsWith(`$${name}:`));
  for (const name of forced) {
    for (const mode of MODES) assert.equal(line(mode, name), line('dark', name), name);
  }
});

test('the high-contrast variables appear only in the high-contrast partials', () => {
  for (const mode of MODES) {
    const scss = colorsScss(mode);
    assert.equal(scss.includes('$hc_inset_color'), mode.endsWith('-hc'), mode);
    assert.equal(scss.includes('$hc_mix_factor'), mode.endsWith('-hc'), mode);
  }
});

test('partials hold variables and imports only: no widget selectors, so no dependency on shell internals', () => {
  for (const [name, scss] of allSheets()) {
    for (const line of scss.split('\n')) {
      assert.match(line, /^(\/\/.*|@import '_(palette|default-colors)\.scss';|\$[a-z0-9_]+: [^;{}]+;|)$/, `${name}: ${line}`);
    }
  }
});

test('text the shell draws, dimmed text included, keeps AA contrast on its surface in every mode', () => {
  // The shell dims secondary text (dates, notification source) with the "insensitive" variables, so they are
  // read as text and must pass 4.5:1, not the lower bar for disabled controls.
  const pairs = [
    ['fg_color', 'bg_color'], ['insensitive_fg_color', 'bg_color'], ['fg_color', 'card_bg_color'],
    ['card_insensitive_fg_color', 'card_bg_color'], ['system_fg_color', 'system_bg_color'],
    ['system_insensitive_fg_color', 'system_bg_color'], ['panel_fg_color', 'panel_bg_color'],
  ];
  const hex = (name, mode) => {
    const { token, mode: forced } = spec(mapping.colors[name]);
    return resolve(tokens, token, forced ?? mode).slice(0, 7);
  };
  for (const mode of MODES) {
    for (const [fg, bg] of pairs) {
      const ratio = contrast(hex(fg, mode), hex(bg, mode));
      assert.ok(ratio >= 4.5, `${mode}: ${fg} on ${bg} is ${ratio.toFixed(2)}:1`);
    }
  }
});

test('metrics come from the radius tokens', () => {
  const scss = metricsScss();
  assert.match(scss, new RegExp(`\\$ndl_radius_control: ${resolve(tokens, 'radius.lg', 'light')};`));
  assert.match(scss, new RegExp(`\\$ndl_radius_popup: ${resolve(tokens, 'radius.xl', 'light')};`));
  assert.match(scss, new RegExp(`\\$ndl_radius_dialog: ${resolve(tokens, 'radius.xxl', 'light')};`));
});

test('one partial per mode plus the metrics', () => {
  assert.deepEqual([...allSheets().keys()].sort(), [...MODES.map((m) => `ndl-colors-${m}.scss`), 'ndl-metrics.scss'].sort());
});
