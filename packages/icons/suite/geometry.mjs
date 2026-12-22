// Plane geometry for the suite icons: SVG path data to polygons, strokes and offsets as polygons,
// and what is left of a shape once others are cut out of it. Everything is on the 24 grid, and a
// shape is a multi-polygon: polygons, each a list of rings, the first its outline, the rest holes.
import clipping from 'polygon-clipping';

/** The farthest a flattened curve strays from the true one, in grid units. */
const TOLERANCE = 0.02;
/** Coordinates are kept to a thousandth, so the same drawing always gives the same numbers. */
const snap = (n) => Math.round(n * 1000) / 1000;
const steps = (radius, sweep) => Math.max(1, Math.ceil(Math.abs(sweep) / (2 * Math.acos(1 - TOLERANCE / Math.max(radius, TOLERANCE * 2)))));

function arc([x0, y0], rx, ry, turn, large, sweep, [x1, y1]) {
  if (!rx || !ry) return [[x1, y1]];
  const phi = (turn * Math.PI) / 180;
  const [cos, sin] = [Math.cos(phi), Math.sin(phi)];
  const [dx, dy] = [(x0 - x1) / 2, (y0 - y1) / 2];
  const [x, y] = [cos * dx + sin * dy, cos * dy - sin * dx];
  let [a, b] = [Math.abs(rx), Math.abs(ry)];
  const grow = Math.sqrt((x / a) ** 2 + (y / b) ** 2);
  if (grow > 1) [a, b] = [a * grow, b * grow];
  const k = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, (a * a * b * b - a * a * y * y - b * b * x * x) / (a * a * y * y + b * b * x * x)));
  const [cx, cy] = [(k * a * y) / b, (-k * b * x) / a];
  const from = Math.atan2((y - cy) / b, (x - cx) / a);
  let by = Math.atan2((-y - cy) / b, (-x - cx) / a) - from;
  if (sweep && by < 0) by += 2 * Math.PI;
  if (!sweep && by > 0) by -= 2 * Math.PI;
  const n = steps(Math.max(a, b), by);
  return Array.from({ length: n }, (_, i) => {
    if (i === n - 1) return [x1, y1];
    const t = from + (by * (i + 1)) / n;
    const [u, v] = [cx + a * Math.cos(t), cy + b * Math.sin(t)];
    return [cos * u - sin * v + (x0 + x1) / 2, sin * u + cos * v + (y0 + y1) / 2];
  });
}

function cubic([x0, y0], [x1, y1], [x2, y2], [x3, y3]) {
  const bend = Math.max(Math.hypot(x0 - 2 * x1 + x2, y0 - 2 * y1 + y2), Math.hypot(x1 - 2 * x2 + x3, y1 - 2 * y2 + y3));
  const n = Math.max(1, Math.ceil(Math.sqrt((0.75 * bend) / TOLERANCE)));
  return Array.from({ length: n }, (_, i) => {
    if (i === n - 1) return [x3, y3];
    const t = (i + 1) / n;
    const s = 1 - t;
    const mix = (a, b, c, d) => s * s * s * a + 3 * s * s * t * b + 3 * s * t * t * c + t * t * t * d;
    return [mix(x0, x1, x2, x3), mix(y0, y1, y2, y3)];
  });
}

const TOKENS = /([MLHVCSAZmlhvcsaz])|([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)/g;
const ARGUMENTS = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, A: 7, Z: 0 };

/** The subpaths of SVG path data, as `{ points, closed }`. */
export function flatten(d) {
  const words = d.match(TOKENS) ?? [];
  const paths = [];
  let [at, start, control, path] = [[0, 0], [0, 0], null, null];
  let [i, command] = [0, null];
  // Arc flags may be written without a space after them ("0 01 2 3"): split them off the number.
  const flag = () => {
    const word = words[i];
    if (word.length === 1) i += 1;
    else words[i] = word.slice(1);
    return word[0] === '1';
  };
  while (i < words.length) {
    if (/[a-z]/i.test(words[i])) command = words[i++];
    else if (command === null || /z/i.test(command)) throw new Error(`path data out of place: ${d}`);
    const kind = command.toUpperCase();
    const relative = command !== kind;
    const [ox, oy] = relative ? at : [0, 0];
    const number = () => Number(words[i++]);
    const point = () => [number() + ox, number() + oy];
    if (ARGUMENTS[kind] > words.length - i + (kind === 'A' ? 2 : 0)) throw new Error(`path data cut short: ${d}`);
    if (kind === 'Z') {
      path.closed = true;
      at = start;
      control = path = null;
      continue;
    }
    if (kind === 'M') {
      at = start = point();
      paths.push((path = { points: [at], closed: false }));
      command = relative ? 'l' : 'L';
      control = null;
      continue;
    }
    if (!path) paths.push((path = { points: [at], closed: false }));
    let added;
    let next = null;
    if (kind === 'L') added = [point()];
    else if (kind === 'H') added = [[number() + ox, at[1]]];
    else if (kind === 'V') added = [[at[0], number() + oy]];
    else if (kind === 'A') {
      const [rx, ry, turn] = [number(), number(), number()];
      const [large, sweep] = [flag(), flag()];
      added = arc(at, rx, ry, turn, large, sweep, point());
    } else {
      const first = kind === 'C' ? point() : control ? [2 * at[0] - control[0], 2 * at[1] - control[1]] : at;
      next = point();
      added = cubic(at, first, next, point());
    }
    path.points.push(...added);
    at = added.at(-1);
    control = next;
  }
  return paths;
}

const same = (a, b) => Math.abs(a[0] - b[0]) < 1e-6 && Math.abs(a[1] - b[1]) < 1e-6;
const tidy = (points) => points.map(([x, y]) => [snap(x), snap(y)]).filter((p, i, all) => i === 0 || !same(p, all[i - 1]));

/** Turn points about the centre of the grid. */
export const turn = (points, degrees) => {
  const [c, s] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  return points.map(([x, y]) => [12 + (x - 12) * c - (y - 12) * s, 12 + (x - 12) * s + (y - 12) * c]);
};

const area = (ring) => ring.reduce((sum, [x, y], i) => sum + x * ring[(i + 1) % ring.length][1] - ring[(i + 1) % ring.length][0] * y, 0) / 2;
export const areaOf = (shape) => shape.reduce((sum, polygon) => sum + polygon.reduce((a, ring, i) => a + (i ? -1 : 1) * Math.abs(area(ring)), 0), 0);

export const union = (shapes) => {
  const some = shapes.filter((s) => s.length);
  return some.length ? clipping.union(...some) : [];
};
export const subtract = (shape, cuts) => {
  const some = cuts.filter((s) => s.length);
  return shape.length && some.length ? clipping.difference(shape, ...some) : shape;
};

/** The inside of path data: overlapping subpaths add up. */
export function face(d, degrees = 0) {
  return union(
    flatten(d)
      .map(({ points }) => tidy(degrees ? turn(points, degrees) : points))
      .filter((ring) => ring.length >= 3)
      .map((ring) => [[ring]]),
  );
}

/** One segment with round ends, `r` to each side. */
function capsule([x0, y0], [x1, y1], r) {
  const n = steps(r, Math.PI);
  const towards = Math.atan2(y1 - y0, x1 - x0);
  const end = (x, y, from) => Array.from({ length: n + 1 }, (_, i) => [snap(x + r * Math.cos(from + (Math.PI * i) / n)), snap(y + r * Math.sin(from + (Math.PI * i) / n))]);
  return [[[...end(x1, y1, towards - Math.PI / 2), ...end(x0, y0, towards + Math.PI / 2)]]];
}

const swept = (points, closed, r) => {
  const line = closed && !same(points[0], points.at(-1)) ? [...points, points[0]] : points;
  return line.slice(1).map((p, i) => capsule(line[i], p, r));
};

/** A polyline cut into dashes of `on`, with `off` between them. */
function dashes(points, on, off) {
  const out = [];
  let [left, drawing, piece] = [on, true, [points[0]]];
  for (let i = 1; i < points.length; i += 1) {
    let from = points[i - 1];
    let length = Math.hypot(points[i][0] - from[0], points[i][1] - from[1]);
    while (length > left) {
      const t = left / length;
      from = [from[0] + (points[i][0] - from[0]) * t, from[1] + (points[i][1] - from[1]) * t];
      if (drawing) out.push([...piece, from]);
      length -= left;
      drawing = !drawing;
      left = drawing ? on : off;
      piece = [from];
    }
    left -= length;
    piece.push(points[i]);
  }
  if (drawing && piece.length > 1) out.push(piece);
  return out;
}

/** What a stroke of `width` with round caps and joins covers. */
export function stroke(d, width, { degrees = 0, dash = null } = {}) {
  return union(
    flatten(d).flatMap(({ points, closed }) => {
      const line = tidy(degrees ? turn(points, degrees) : points);
      if (!dash) return swept(line, closed, width / 2);
      return dashes(closed ? [...line, line[0]] : line, ...dash).flatMap((piece) => swept(piece, false, width / 2));
    }),
  );
}

/** A shape grown by `by` on every side, with round corners. */
export const grow = (shape, by) => union([shape, ...shape.flatMap((polygon) => polygon.flatMap((ring) => swept(ring, true, by)))]);

/** Points a ring can lose without its outline moving more than `slack`. */
function simplify(ring, slack) {
  const keep = (from, to) => {
    const [a, b] = [ring[from], ring[to % ring.length]];
    const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
    let [far, at] = [slack, -1];
    for (let i = from + 1; i < to; i += 1) {
      const [x, y] = ring[i];
      const off = length < 1e-9 ? Math.hypot(x - a[0], y - a[1]) : Math.abs((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / length;
      if (off > far) [far, at] = [off, i];
    }
    return at < 0 ? [ring[from]] : [...keep(from, at), ...keep(at, to)];
  };
  // Start from the two points farthest apart horizontally: a ring has no ends of its own.
  let [low, high] = [0, 0];
  ring.forEach(([x], i) => {
    if (x < ring[low][0]) low = i;
    if (x > ring[high][0]) high = i;
  });
  ring = [...ring.slice(low), ...ring.slice(0, low)];
  high = (high - low + ring.length) % ring.length;
  return [...keep(0, high), ...keep(high, ring.length)];
}

/** Smaller than this, a piece or a hole is a leftover of the cutting and not part of the drawing. */
const SLIVER = 0.08;
const hundredth = (n) => Math.round(n * 100) / 100;

/**
 * The rings of a shape, ready to write down: slivers gone, points thinned and on a hundredth of the
 * grid. An outline runs clockwise on screen and a hole the other way, so the shape is always on the
 * same side of the ring.
 */
export function rings(shape) {
  return shape
    .filter((polygon) => Math.abs(area(polygon[0])) > SLIVER)
    .flatMap((polygon) => polygon.map((ring, i) => ({ ring, hole: i > 0 })))
    .filter(({ ring }) => Math.abs(area(ring)) > SLIVER)
    .map(({ ring, hole }) => {
      const open = same(ring[0], ring.at(-1)) ? ring.slice(0, -1) : ring;
      const points = simplify(open, 0.012)
        .map(([x, y]) => [hundredth(x), hundredth(y)])
        .filter((p, i, all) => !same(p, all[(i + all.length - 1) % all.length]));
      return area(points) > 0 === hole ? points.reverse() : points;
    });
}
