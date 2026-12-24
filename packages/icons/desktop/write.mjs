// Writes the desktop's icons to `dist/desktop`: `symbolic` and `scalable`, the two folders of a
// freedesktop icon theme, and `apps`, the system's applications.
//
//     npm run desktop -w @nodalia/icons
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { files as apps } from './apps.mjs';
import { files as symbolic } from './build.mjs';
import { files as scalable } from './color.mjs';

const OUT = new URL('../dist/desktop/', import.meta.url);
rmSync(OUT, { recursive: true, force: true });
for (const [folder, files] of Object.entries({ symbolic: symbolic(), scalable: scalable(), apps: apps() })) {
  for (const [path, content] of files) {
    const file = new URL(`${folder}/${path}`, OUT);
    mkdirSync(new URL('.', file), { recursive: true });
    writeFileSync(file, content);
  }
  console.log(`${folder}: ${files.length} files`);
}
