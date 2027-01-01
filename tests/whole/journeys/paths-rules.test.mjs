// A page, a comment or a test that names a file of the repository names one that is there: a file that moved leaves whoever reads
// the old name looking for it. This reads the pages, the code and the tests, and opens no app.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const ROOT = path.resolve(import.meta.dirname, '../../..');
const SELF = path.relative(ROOT, import.meta.filename).split(path.sep).join('/');

/** What is read: the pages, the project's own guides for who works on it, and the code and the tests of the app. */
const READ = /^((docs|tests|mobile|crates|src-tauri|ui\/src|\.agents\/skills\/vivarium-[\w-]+)\/.*|(release\/)?README\.md|CONTRIBUTING\.md|AGENTS\.md)$/;
/** The files that are text. `src-tauri/gen` is written by the build. */
const TEXT = /^(?!src-tauri\/gen\/).*\.(md|rs|tsx?|mjs|js|html|s?css|toml|sh|c|m|swift)$/;

/** Named though no fresh copy holds them, each with what makes it. */
const MADE = new Map([
  ['release/out', 'the files of a version, made by the release script and left out by .gitignore'],
  ['src/generated', 'the editor of the phone built into its app, made by `pnpm editor` and left out by mobile/.gitignore'],
  ['mobile/ios', 'the native project of the phone, made by `pnpm ios` and left out by mobile/.gitignore'],
  ['gdd/checks/node_modules', 'the tools of the gates, installed by gdd/checks/install.sh'],
]);

const files = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], { cwd: ROOT, encoding: 'utf8' })
  .split('\0')
  .filter((file) => file !== '' && existsSync(path.join(ROOT, file)));
const there = new Set(files);
for (const file of files) {
  for (let folder = path.posix.dirname(file); folder !== '.'; folder = path.posix.dirname(folder)) there.add(folder);
}
/** Every end of every path: `cloud/api.rs` of `crates/engine/src/cloud/api.rs`. */
const ends = new Set([...there].flatMap((one) => one.split('/').map((_, at, parts) => parts.slice(at).join('/'))));
/** The names folders of the repository have. A folder of an author's work (`conversations/`) is not one of them. */
const FOLDERS = new Set(files.flatMap((file) => file.split('/').slice(0, -1)));

/** A path that begins with a folder of the repository, outside a longer path or an address. */
const TOPS = [...new Set(files.filter((file) => file.includes('/')).map((file) => file.split('/')[0]))];
const NAMED = new RegExp(`(?<![\\w@.~$/\\\\}-])(?:${TOPS.map(literal).join('|')})/[\\w@.\\-/*{},<>]*`, 'g');
/**
 * A name given by its end, between backticks: a file of code (`cloud/api.rs`, or `phone.rs` alone) or a folder of two
 * pieces or more (`cloud/api/`).
 */
const SHORT = /`((?:[\w@.-]+\/)+[\w@.-]+\.(?:rs|tsx?|mjs|js|swift|css|sh|py)|[\w-]+\.rs|(?:[\w-]+\/){2,})(?::\d+)?`/g;
/** The comment of a line of code: what it says to a person. */
const COMMENT = /(?:^\s*(?:\/\/|\/\*|\*|#)|\s\/\/\s|\/\*)(.*)/;
/** Where a link of a page goes, when it is not an address of the web or a place of the same page. */
const LINK = /\]\((?![a-z]+:|#)([^)\s#]+)/g;
/** What a page shows as it is typed: a link in there is an example, not a link. */
const FENCED = /^ *(```+|~~~+)[\s\S]*?^ *\1/gm;

function literal(text) {
  return text.replace(/[.+^$()|[\]\\?*{}]/g, '\\$&');
}

/** `a/{b,c}.ts` is two names. */
function each(name) {
  const [, before, among, after] = /^([^{]*)\{([^}]*)\}(.*)$/.exec(name) ?? [];
  return among === undefined ? [name] : among.split(',').flatMap((one) => each(before + one + after));
}

/** Whether a file or a folder answers to the name, in which `*` and `<what>` stand for any one piece. */
function answers(name) {
  if (!/[*<]/.test(name)) return there.has(name);
  const pattern = name.split(/\*+|<[^>]*>/).map(literal).join('[^/]*');
  return [...there].some((one) => new RegExp(`^${pattern}$`).test(one));
}

/** A name is written from the root, or from a folder above the file that says it, or from the sources of one. */
function found(name, file) {
  const above = [''];
  for (let folder = path.posix.dirname(file); folder !== '.'; folder = path.posix.dirname(folder)) above.push(folder);
  return above.some((folder) => [folder, path.posix.join(folder, 'src')].some((from) => answers(path.posix.join(from, name))));
}

/** The names a line says that nothing answers to. */
function missing(line, file) {
  return [...line.matchAll(NAMED)]
    .map(([name]) => name.replace(/[.,]+$/, '').replace(/\/+$/, ''))
    .flatMap(each)
    .filter((name) => !MADE.has(name) && !found(name, file));
}

/** The names a page or a comment gives by their end that no path ends with. */
function unended(line, file) {
  const said = file.endsWith('.md') ? line : (COMMENT.exec(line)?.[1] ?? '');
  return [...said.matchAll(SHORT)]
    .map(([, name]) => name.replace(/\/$/, ''))
    .filter((name) => /\.\w+$/.test(name) || FOLDERS.has(name.split('/')[0]))
    .filter((name) => ![...MADE.keys()].some((made) => name === made || name.startsWith(`${made}/`)))
    .filter((name) => !ends.has(name) && !found(name, file));
}

/** The links of a page that lead nowhere. */
function broken(text, file) {
  return [...text.replace(FENCED, '').matchAll(LINK)]
    .map(([, to]) => to.replace(/\/+$/, ''))
    .filter((to) => !there.has(path.posix.join(path.posix.dirname(file), to)));
}

const read = files.filter((file) => READ.test(file) && TEXT.test(file) && file !== SELF);
const textOf = (file) => readFileSync(path.join(ROOT, file), 'utf8');

test('every file of the repository that a page, a comment or a test names is there', () => {
  assert.ok(read.length > 1000, `the files were read: ${read.length}`);
  const guides = ['AGENTS.md', '.agents/skills/vivarium-ui/SKILL.md'];
  assert.deepEqual(guides.filter((file) => !read.includes(file)), [], 'the guides are read');
  const gone = read.flatMap((file) =>
    textOf(file)
      .split('\n')
      .flatMap((line, at) => missing(line, file).map((name) => `${file}:${at + 1}: ${name}`)),
  );
  assert.deepEqual(gone, []);
});

test('every name a page or a comment gives by the end of its path is the end of one', () => {
  const gone = read.flatMap((file) =>
    textOf(file)
      .split('\n')
      .flatMap((line, at) => unended(line, file).map((name) => `${file}:${at + 1}: ${name}`)),
  );
  assert.deepEqual(gone, []);
});

test('every link from a page to a file of the repository leads to one', () => {
  const pages = read.filter((file) => file.endsWith('.md'));
  assert.deepEqual(pages.flatMap((file) => broken(textOf(file), file).map((to) => `${file}: ${to}`)), []);
});

test('every name that only a build makes is still said somewhere', () => {
  const all = read.map(textOf).join('\n');
  assert.deepEqual([...MADE.keys()].filter((name) => !all.includes(name)), []);
});
