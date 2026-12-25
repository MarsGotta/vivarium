// Gathers into one text the licenses of everything the app ships: the notices of the repository, what the dictation library links,
// the fonts, the interface's packages as Angular lists them, and every crate in the binary with the license text it was published with.
// Usage: node release/licenses.mjs <output file>
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const out = process.argv[2];
if (!out) throw new Error('usage: node release/licenses.mjs <output file>');
const TARGET = 'aarch64-apple-darwin';
const run = (...args) => execFileSync('cargo', args, { encoding: 'utf8', maxBuffer: 1 << 28 });
const read = (file) => readFileSync(file, 'utf8').trim();
const isLicense = (name) => /^(licen[cs]e|copying|notice|unlicense|copyright)/i.test(name);

/** The crates compiled into the app: its normal dependencies on this kind of Mac, without what only builds it. */
function shippedCrates() {
  const names = new Set(run('tree', '-p', 'vivarium-app', '-e', 'normal,no-proc-macro', '--target', TARGET, '--prefix', 'none', '--format', '{p}', '--locked')
    .split('\n').map((line) => /^(\S+) v(\S+)/.exec(line)).filter(Boolean).map(([, name, version]) => `${name} ${version}`));
  return JSON.parse(run('metadata', '--format-version', '1', '--locked', '--filter-platform', TARGET)).packages
    .filter((one) => one.source && names.has(`${one.name} ${one.version}`))
    .sort((a, b) => a.name.localeCompare(b.name));
}

/** The same text once, under all the crates that carry it. */
function crateLicenses() {
  const texts = new Map();
  const bare = [];
  for (const one of shippedCrates()) {
    const folder = path.dirname(one.manifest_path);
    const files = readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isFile() && isLicense(entry.name));
    const title = `${one.name} ${one.version} (${one.license ?? 'see its text'})`;
    if (files.length === 0) bare.push(`${title}, ${one.repository ?? 'no repository named'}`);
    for (const { name } of files) {
      const text = read(path.join(folder, name));
      texts.set(text, [...(texts.get(text) ?? []), title]);
    }
  }
  return { texts, bare };
}

const section = (title, text) => `${'='.repeat(80)}\n${title}\n${'='.repeat(80)}\n\n${text}\n`;
const { texts, bare } = crateLicenses();
const linked = readdirSync('release/licenses').sort().map((name) => section(`Linked with the dictation library: ${path.parse(name).name}`, read(path.join('release/licenses', name))));

writeFileSync(out, [
  section('Vivarium', read('LICENSE')),
  section('Notices', read('THIRD_PARTY_NOTICES.md')),
  ...linked,
  section('Literata, the typeface of the prose', read('ui/node_modules/@fontsource-variable/literata/LICENSE')),
  section('Inter, the typeface of the interface', read('ui/node_modules/@fontsource-variable/inter/LICENSE')),
  section('Kimen, the components and icons of the interface', read('ui/node_modules/@kimen/elements/NOTICE')),
  section('Packages of the interface', read('ui/dist/vivarium/3rdpartylicenses.txt')),
  ...[...texts].map(([text, crates]) => section(`Rust crates:\n${crates.join('\n')}`, text)),
  section('Rust crates published without a license file, under the license they declare', bare.join('\n')),
].join('\n'));
console.log(`licenses: ${texts.size} texts of crates, ${bare.length} crates without a file`);
