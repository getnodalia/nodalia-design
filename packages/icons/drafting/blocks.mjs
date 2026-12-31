// The blocks of a diagram, Ábaco's library (`signal-*`): what each one does to a signal, never a box
// with a picture in it. Grey is the axis or the signal that comes in, the app's accent what the
// block makes, blue where it can be set.
import { circle, line, poly, rect } from './kit.mjs';

const base = (k, y = 25) => k.old(line(4, y, 28, y));
const cross = (k) => k.old(line(4, 16, 28, 16) + line(16, 4, 16, 28));
const wave = (x, y, w, a) => `M${x} ${y}C${x + w * 0.18} ${y - a * 1.8} ${x + w * 0.32} ${y - a * 1.8} ${x + w * 0.5} ${y}S${x + w * 0.82} ${y + a * 1.8} ${x + w} ${y}`;
const page = (k) => k.plate(rect(4, 5, 24, 22, 2.5));

const of = (drawings) => Object.fromEntries(Object.entries(drawings).map(([name, draw]) => [`signal-${name}`, ['blocks', draw]]));

export const BLOCKS = of({
  constant: (k) => { base(k); k.made('M4 11H28'); k.pick(16, 11); },
  step: (k) => { base(k); k.made('M4 25H14V8H28'); },
  ramp: (k) => { base(k); k.made('M4 25H10L27 7'); },
  sine: (k) => { k.old('M4 16H28'); k.made(wave(4, 16, 24, 8)); },
  pulse: (k) => { base(k); k.made('M4 25H9V9H16V25H22V9H28'); },
  wave: (k) => { k.old('M4 16H28'); k.made('M4 16V7H12V25H20V7H28V16'); },
  chirp: (k) => { k.old('M4 16H28'); k.made('M4 16C6 6 10 6 12 16S16 26 18 16S20.500 6 22 16S23.700 26 24.800 16S26.500 7 27.500 13'); },
  clock: (k) => { k.shape(circle(16, 16, 11.5)); k.old('M16 9.500V16L20.500 19'); },
  ground: (k) => { k.old('M16 4V14'); k.made('M5 14H27M9.500 20H22.500M13.500 26H18.500'); },
  noise: (k) => { k.old('M4 16H28'); k.made('M4 17L6.500 9L9 22L11.500 12L14 25L16.500 7L19 20L21.500 11L24 23L26 13L28 16'); },
  table: (k) => { page(k); k.solid('M6.500 5H25.500A2.500 2.500 0 0 1 28 7.500V11H4V7.500A2.500 2.500 0 0 1 6.500 5Z'); k.thin('M4 16.300H28M4 21.600H28M13 11V27'); },
  inport: (k) => { k.old('M18 6H25A2.500 2.500 0 0 1 27.500 8.500V23.500A2.500 2.500 0 0 1 25 26H18'); k.arrow(4, 16, 20, 16, 'made'); },
  outport: (k) => { k.old('M14 6H7A2.500 2.500 0 0 0 4.500 8.500V23.500A2.500 2.500 0 0 0 7 26H14'); k.arrow(12, 16, 28, 16, 'made'); },
  scope: (k) => { page(k); k.thin('M4 16H28M12 5V27M20 5V27'); k.made(wave(6.5, 16, 19, 5.5)); },
  workspace: (k) => { k.arrow(16, 3.5, 16, 17, 'made'); k.old('M5 17V25.500A2 2 0 0 0 7 27.500H25A2 2 0 0 0 27 25.500V17'); },
  display: (k) => { k.plate(rect(3.5, 8, 25, 16, 2.5)); k.pen('M8.500 13L11 11.500V20.500', 'made', 2.2); k.solid(circle(15, 20, 1.3)); k.pen('M18.500 11.500H23.500L20.500 20.500', 'made', 2.2); },
  terminator: (k) => { k.old('M4 16H18'); k.made('M19 7V25'); k.pen('M24 11V21', 'made', 2.2); },
  stop: (k) => { k.shape('M11.200 4.500H20.800L27.500 11.200V20.800L20.800 27.500H11.200L4.500 20.800V11.200Z'); k.solid(rect(11.5, 11.5, 9, 9, 1), 'old'); },
  gain: (k) => { k.shape(poly(8, 5, 27, 16, 8, 27)); k.old('M3 16H8'); },
  product: (k) => { k.made('M8 8L24 24M24 8L8 24'); k.pick(16, 16); },
  function: (k) => { k.old('M9 4.500C5 11 5 21 9 27.500M23 4.500C27 11 27 21 23 27.500'); k.made('M11.500 11L20.500 21M20.500 11L11.500 21'); },
  angle: (k) => { k.old('M27 25H5L22 7'); k.made('M17.500 25C17.500 20.500 16 17.500 13.700 15.600'); },
  modulo: (k) => { base(k); k.made('M4 25L12 9V25L20 9V25L28 9'); },
  saturation: (k) => { k.guide('M4 8H28M4 24H28'); k.made('M4 24H10L22 8H28'); },
  'dead-zone': (k) => { cross(k); k.made('M5 26L12 16H20L27 6'); },
  bias: (k) => { k.old('M4 25C12 25 14 17 28 17'); k.made('M4 16C12 16 14 8 28 8'); k.arrow(16, 20, 16, 13); },
  rounding: (k) => { k.old('M5 27L27 5'); k.made('M5 25H11V18H18V11H25V5'); },
  extremes: (k) => { k.old('M4 27V5'); k.made('M8 20C12 20 12 8 17 8S22 24 28 24'); k.snap(17, 8); k.pick(26, 24); },
  relational: (k) => { k.made('M22 6L8 13L22 20'); k.old('M8 26H22'); },
  logical: (k) => { k.shape('M9 6H15A10 10 0 0 1 15 26H9Z'); k.old('M3 11H9M3 21H9M25 16H29'); },
  switch: (k) => { k.old('M3 8H9M3 24H9M23 16H29'); k.made('M10.500 9L22 15.500'); k.solid(circle(9, 8, 2.2), 'old'); k.solid(circle(9, 24, 2.2), 'old'); k.solid(circle(22.5, 16, 2.2)); },
  relay: (k) => { cross(k); k.made('M4 24H20V8H28'); k.pen('M12 24V8H20', 'made', 1.7); },
  quantizer: (k) => { cross(k); k.made('M5 25H11V20H16V12H21V7H27'); },
  lookup: (k) => { k.old('M5 4V27H28'); k.made('M8 22L13 13L19 17L26 7'); for (const [x, y] of [[13, 13], [19, 17]]) k.pick(x, y); },
  transpose: (k) => { k.plate(rect(4, 18, 14, 9, 1.5)); k.shape(rect(19, 4, 9, 14, 1.5)); k.arrow(8, 14, 15.5, 7); },
  dot: (k) => { k.old('M8 7H4.500V25H8M24 7H27.500V25H24'); k.solid(circle(16, 16, 3.6)); },
  mux: (k) => { k.old('M4 8H14M4 16H14M4 24H14'); k.solid(rect(14, 4.5, 4, 23, 1)); k.made('M18 16H28.500'); },
  demux: (k) => { k.made('M18 8H28M18 16H28M18 24H28'); k.solid(rect(14, 4.5, 4, 23, 1), 'old'); k.old('M3.500 16H14'); },
  selector: (k) => { for (const y of [5, 20]) k.plate(rect(5, y, 12, 7, 1.5)); k.shape(rect(5, 12.5, 12, 7, 1.5)); k.arrow(17, 16, 28, 16); },
  goto: (k) => { k.old('M3 16H8'); k.shape('M8 9H20L27.500 16L20 23H8Z'); },
  from: (k) => { k.shape('M4.500 9H17L24.500 16L17 23H4.500L10 16Z'); k.old('M24.500 16H29'); },
  subsystem: (k) => { k.plate(rect(4, 6, 24, 20, 2.5)); k.solid(rect(8, 11, 6, 5, 1)); k.solid(rect(18, 16, 6, 5, 1)); k.pen('M14 13.500H16V18.500H18', 'made', 1.7); },
  integrator: (k) => { k.made('M21 6.500C20.400 4.500 16.500 4.100 15.800 8L13.200 24C12.500 28 8.700 27.500 8 25.500'); k.old('M23 21H28'); },
  derivative: (k) => { k.old('M4 25C12 25 14 7 28 7'); k.made('M7.500 24L25 6.500'); k.snap(16, 15.5); },
  body: (k) => { k.plate('M4 11L16 5L28 11V21L16 27L4 21Z'); k.old('M4 11L16 17L28 11M16 17V27'); k.arrow(16, 17, 16, 2.5, 'made'); },
  attitude: (k) => { k.old('M12 20L4 26'); k.made('M12 20V5M12 20H28'); k.arrow(12, 20, 12, 3.5, 'made'); k.arrow(12, 20, 28.5, 20); },
  transfer: (k) => { k.shape(rect(11, 4, 10, 8, 1.2)); k.old('M5 16H27'); k.plate(rect(8, 20, 16, 8, 1.2)); },
  poles: (k) => { cross(k); k.made('M7 7L12.500 12.500M12.500 7L7 12.500'); k.pen(circle(22.5, 22, 3.4), 'pick', 2.2); },
  states: (k) => { k.old('M9 4.500H4.500V27.500H9M23 4.500H27.500V27.500H23'); for (const [x, y, r] of [[11.5, 11, 'made'], [20.5, 11, 'old'], [11.5, 21, 'old'], [20.5, 21, 'made']]) k.solid(circle(x, y, 2.4), r); },
  control: (k) => { k.guide('M4 9.500H28'); k.old('M4 4V27H28'); k.made('M5.500 26C8 4 13 3.500 16 9.500S21 10 28 9.500'); },
  delay: (k) => { k.old('M4 25C8 25 8 9 14 9'); k.made('M14 25C18 25 18 9 28 9'); k.arrow(6, 17, 15, 17); },
  'unit-delay': (k) => { k.made('M5 11H16L5 25H16'); k.pen('M19 8.500H23.500M26 5L28 4V12', 'old', 2); },
  hold: (k) => { k.old('M4 26C10 26 12 8 28 6'); k.made('M4 25H10V19H16V12H22V8H28'); },
  rate: (k) => { k.old('M4 25H9V7H28'); k.made('M9 25L21 7H28'); },
});
