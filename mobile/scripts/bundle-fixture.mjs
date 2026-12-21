// Packs the invented author space in fixtures/mobile-space (two works: a serial and a collection) into one JSON file the app can unpack into
// its documents folder on first launch. Text files only; the output is a build artifact and is not committed.
import { mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const source = join(here, '..', '..', 'fixtures', 'mobile-space');
const target = join(here, '..', 'src', 'generated', 'space-fixture.json');

const files = {};
const walk = (directory) => {
  for (const name of readdirSync(directory).sort()) {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) walk(path);
    else files[relative(source, path).split('\\').join('/')] = readFileSync(path, 'utf8');
  }
};
walk(source);

mkdirSync(dirname(target), { recursive: true });
writeFileSync(target, `${JSON.stringify({ files }, null, 2)}\n`);
console.log(`${Object.keys(files).length} files packed into ${relative(process.cwd(), target)}`);
