// The drawing kit of NDL's drafting icons: flat 32 x 32 drawings coloured by what each part
// means. A drawing calls the kit by meaning (`made`, `old`, `pick`, `gone`...), never by colour,
// so an app recolours finished artwork with its own accent and theme.
//
// Every icon is drawn twice: with all its detail, and `small` (under 26 points), where strokes
// are heavier and the drawing leaves out what would only be noise.

/** The colour roles, with NDL's display colours for a light and a dark interface. */
export const ROLES = {
  ink: ['#232833', '#eef0f5'],
  old: ['#4b5567', '#c2c9d6'],
  'old-fill': ['#dde3ec', '#4c5364'],
  made: ['#b0592f', '#f2a67e'],
  'made-fill': ['#f3d3c0', '#74452f'],
  pick: ['#2768c9', '#7db0ff'],
  'pick-fill': ['#cfe0fa', '#2f4d7d'],
  gone: ['#cf3d3d', '#ff8078'],
  snap: ['#2c8f5c', '#6bd39b'],
  guide: ['#8d95a6', '#8a92a4'],
  light: ['#e0a11b', '#f4c251'],
  halo: ['#ffffff', '#242730'],
};

const n = (v) => Math.round(v * 100) / 100;

/** The arguments each path command takes. */
const ARGS = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, A: 7, Z: 0 };

/** The same path in absolute M L C A Z, the only commands the drawing code reads. */
export function absolute(d) {
  const tokens = d.match(/[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)/g) ?? [];
  let [x, y, sx, sy, i, command, out] = [0, 0, 0, 0, 0, 'M', ''];
  let control = null;
  while (i < tokens.length) {
    if (/[a-zA-Z]/.test(tokens[i])) command = tokens[i++];
    const kind = command.toUpperCase();
    const own = command !== kind;
    const [ox, oy] = own ? [x, y] : [0, 0];
    const a = tokens.slice(i, i + ARGS[kind]).map(Number);
    i += ARGS[kind];
    const at = (from) => a.slice(from).map((v, j) => v + (j % 2 ? oy : ox));
    let next = null;
    if (kind === 'Z') {
      out += 'Z';
      [x, y] = [sx, sy];
    } else if (kind === 'H' || kind === 'V') {
      if (kind === 'H') x = a[0] + ox;
      else y = a[0] + oy;
      out += `L${n(x)} ${n(y)}`;
    } else if (kind === 'A') {
      [x, y] = [a[5] + ox, a[6] + oy];
      out += `A${n(a[0])} ${n(a[1])} ${a[2]} ${a[3]} ${a[4]} ${n(x)} ${n(y)}`;
    } else if (kind === 'M' || kind === 'L') {
      [x, y] = at(0);
      if (kind === 'M') [sx, sy] = [x, y];
      out += `${kind}${n(x)} ${n(y)}`;
      if (kind === 'M') command = own ? 'l' : 'L';
    } else {
      let c = at(0);
      if (kind === 'S') c = [...(control ? [2 * x - control[0], 2 * y - control[1]] : [x, y]), ...c];
      if (kind === 'Q') c = [x + (2 / 3) * (c[0] - x), y + (2 / 3) * (c[1] - y), c[2] + (2 / 3) * (c[0] - c[2]), c[3] + (2 / 3) * (c[1] - c[3]), c[2], c[3]];
      out += `C${c.map(n).join(' ')}`;
      next = [c[2], c[3]];
      [x, y] = [c[4], c[5]];
    }
    control = next;
  }
  return out;
}

/** An open polyline through x, y pairs. */
export const line = (...p) => {
  let d = '';
  for (let i = 0; i < p.length; i += 2) d += `${i ? 'L' : 'M'}${n(p[i])} ${n(p[i + 1])}`;
  return d;
};
/** A closed polygon. */
export const poly = (...p) => `${line(...p)}Z`;
export const ellipse = (x, y, a, b) =>
  `M${n(x - a)} ${n(y)}A${a} ${b} 0 1 0 ${n(x + a)} ${n(y)}A${a} ${b} 0 1 0 ${n(x - a)} ${n(y)}Z`;
export const circle = (x, y, r) => ellipse(x, y, r, r);
/** A rectangle, with rounded corners when `r` is given. */
export const rect = (x, y, w, h, r = 0) => {
  if (!r) return poly(x, y, x + w, y, x + w, y + h, x, y + h);
  const a = (dx, dy) => `A${r} ${r} 0 0 1 ${n(dx)} ${n(dy)}`;
  return `M${n(x + r)} ${n(y)}L${n(x + w - r)} ${n(y)}${a(x + w, y + r)}L${n(x + w)} ${n(y + h - r)}${a(x + w - r, y + h)}L${n(x + r)} ${n(y + h)}${a(x, y + h - r)}L${n(x)} ${n(y + r)}${a(x + r, y)}Z`;
};
/** A regular polygon with a corner at the top. */
export const regular = (x, y, r, sides) =>
  poly(...Array.from({ length: sides }, (_, i) => {
    const t = (i / sides) * 2 * Math.PI - Math.PI / 2;
    return [x + r * Math.cos(t), y + r * Math.sin(t)];
  }).flat());

const headOf = (x, y, dx, dy, size, spread) => {
  const l = Math.hypot(dx, dy) || 1;
  const [u, v] = [dx / l, dy / l];
  return poly(x, y, x - u * size - v * size * spread, y - v * size + u * size * spread, x - u * size + v * size * spread, y - v * size - u * size * spread);
};

/** A new sheet to draw one icon on. */
export function kit(small) {
  const parts = [];
  const heavier = small ? 1.25 : 1;
  const add = (d, { fill, stroke, width = 0, dash } = {}) =>
    parts.push({ d: absolute(d), fill, stroke, width: stroke ? n(width) : 0, dash });
  const pen = (d, role, width, extra = {}) => add(d, { stroke: role, width: width * heavier, ...extra });
  const k = {
    small,
    parts,
    /** A stroke in any role, for lettering and marks. */
    pen: (d, role, width) => pen(d, role, width),
    /** What is already in the drawing. */
    old: (d) => pen(d, 'old', 1.7),
    /** A light line of the drawing: an extension line, a rule. */
    thin: (d) => pen(d, 'old', 1.2),
    /** What the tool makes or changes. */
    made: (d) => pen(d, 'made', 2.5),
    /** A lighter line of what it makes: a dimension line. */
    dim: (d) => pen(d, 'made', 1.7),
    /** A filled shape, existing or made. */
    plate: (d, role = 'old') => pen(d, role, 1.7, { fill: `${role}-fill` }),
    /** The same as `plate` with the heavier outline of a line the tool draws. */
    shape: (d) => pen(d, 'made', 2.5, { fill: 'made-fill' }),
    solid: (d, role = 'made') => add(d, { fill: role, stroke: role, width: 0.8 }),
    /** A construction line the tool shows while it works. */
    guide: (d) => pen(d, 'pick', 1.2, { dash: [2.6, 2.4] }),
    /** Where something was. */
    ghost: (d) => pen(d, 'guide', 1.4, { dash: [2.6, 2.4] }),
    /** What goes away. */
    gone: (d) => pen(d, 'gone', 2.1, { dash: [3, 2.6] }),
    /** A point the person picks. */
    pick: (x, y) => add(rect(x - 2.3, y - 2.3, 4.6, 4.6, 0.8), { fill: 'pick', stroke: 'halo', width: 1.1 }),
    /** A point the drawing finds: a centre, a tangency. */
    snap: (x, y) => add(circle(x, y, 2.1), { fill: 'snap', stroke: 'halo', width: 0.9 }),
    /** A motion. */
    arrow(x0, y0, x1, y1, role = 'pick') {
      const l = Math.hypot(x1 - x0, y1 - y0);
      const [u, v] = [(x1 - x0) / l, (y1 - y0) / l];
      pen(line(x0, y0, x1 - u * 4, y1 - v * 4), role, 2.3);
      add(headOf(x1, y1, u, v, 6.4, 0.6), { fill: role, stroke: role, width: 0.8 });
    },
    /** An arrow head alone, pointing along dx, dy. */
    tip: (x, y, dx, dy, role = 'made') => add(headOf(x, y, dx, dy, small ? 6 : 5.4, 0.5), { fill: role, stroke: role, width: 0.6 }),
    /** Clears the ground under a badge, so it reads over the drawing. */
    clear: (d, width = 3) => add(d, { fill: 'halo', stroke: 'halo', width }),
    cursor(x, y, s = 1) {
      const p = [0, 0, 0, 10.5, 2.6, 8.2, 4.4, 12, 6.3, 11.1, 4.6, 7.4, 8, 7.2];
      add(poly(...p.map((v, i) => v * s + (i % 2 ? y : x))), { fill: 'ink', stroke: 'halo', width: 1.2 });
    },
  };
  return k;
}
