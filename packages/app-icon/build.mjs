// SPDX-License-Identifier: MIT
// Escribe svg/<estilo>/<app>.svg a partir de los dibujos de draw/. Con --check solo comprueba que
// los archivos están al día.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const check = process.argv.includes('--check');
const stale = [];
let apps;
for (const style of ['obra', 'cara', 'pieza']) {
  const icons = (await import(`./draw/${style}.mjs`)).default;
  const names = Object.keys(icons).sort((a, b) => a.localeCompare(b, 'en'));
  apps ??= names;
  if (names.join() !== apps.join()) throw new Error(`${style} no tiene las mismas apps que obra`);
  fs.mkdirSync(path.join(here, 'svg', style), { recursive: true });
  for (const app of names) {
    const file = path.join(here, 'svg', style, `${app}.svg`);
    const svg = `${icons[app]()}\n`;
    if (fs.existsSync(file) && fs.readFileSync(file, 'utf8') === svg) continue;
    if (check) stale.push(path.relative(here, file));
    else fs.writeFileSync(file, svg);
  }
}
if (stale.length) {
  console.error(`Sin actualizar (node packages/app-icon/build.mjs): ${stale.join(', ')}`);
  process.exit(1);
}
