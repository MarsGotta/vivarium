// A prepared author space for one test file: a fresh copy of fixtures/tidewater-space in a temporary
// folder outside the repository, made a git repository with no uncommitted changes. A test never
// edits a fixture in place.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, realpathSync, lstatSync, rmSync, statSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { FIXTURES } from './paths.mjs';

const GIT_ENV = {
  ...process.env,
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_SYSTEM: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Fixture',
  GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
  GIT_COMMITTER_NAME: 'Fixture',
  GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
};

/** Runs git in `dir` with no user or system configuration, so line endings and ignores are git's own. */
export function git(dir, ...args) {
  return execFileSync('git', ['-c', 'core.autocrlf=false', '-c', 'core.fsmonitor=false', ...args], {
    cwd: dir,
    env: GIT_ENV,
    encoding: 'utf8',
  });
}

/**
 * Copies a fixture folder (default: the prepared Tidewater space) to a new temporary folder, then
 * copies each addition `[from under fixtures/, to inside the space]` and commits everything. `root` is the
 * folder the space is made in: a temporary folder unless a test says another place.
 */
export function makeSpace({ from = 'tidewater-space', additions = [], gitRepo = true, root = tmpdir() } = {}) {
  const dir = realpathSync(mkdtempSync(path.join(root, 'vivarium-space-')));
  cpSync(path.join(FIXTURES, from), dir, { recursive: true });
  for (const [source, target] of additions) {
    cpSync(path.join(FIXTURES, source), path.join(dir, target), { recursive: true });
  }
  if (gitRepo) {
    git(dir, 'init', '-q', '-b', 'main');
    git(dir, 'add', '-A');
    git(dir, 'commit', '-q', '-m', 'Prepared space');
    const dirty = git(dir, 'status', '--porcelain', '--untracked-files=all', '--ignored');
    if (dirty !== '') throw new Error(`the prepared space is not clean:\n${dirty}`);
  }
  return dir;
}

/**
 * Removes a space once nothing writes in it any more. A process that is ending, such as the app that was just
 * closed or a git it started, may still add a file while the folder is being removed: that is retried a few
 * times, a moment apart, instead of failing the test that already passed.
 */
export function removeSpace(dir) {
  for (let attempt = 1; ; attempt += 1) {
    try {
      rmSync(dir, { recursive: true, force: true });
      return;
    } catch (error) {
      if (attempt >= 8 || !['ENOTEMPTY', 'EBUSY', 'EPERM'].includes(error.code)) throw error;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 250 * attempt);
    }
  }
}

/** Every file and folder under `dir` except `.git/`, with each file's SHA-256: what "no file changed" compares. */
export function snapshot(dir, { skipGit = true } = {}) {
  const entries = {};
  const walk = (rel) => {
    let names;
    try {
      names = readdirSync(path.join(dir, rel)).sort();
    } catch (error) {
      if (error.code === 'ENOENT') return;
      throw error;
    }
    for (const name of names) {
      // The store's temp files of an in-flight write are not the author's files.
      if (name.includes('.vivarium-tmp-')) continue;
      const relPath = rel ? `${rel}/${name}` : name;
      if (skipGit && relPath === '.git') continue;
      try {
        const stat = lstatSync(path.join(dir, relPath));
        if (stat.isDirectory()) {
          entries[`${relPath}/`] = 'folder';
          walk(relPath);
        } else {
          entries[relPath] = createHash('sha256').update(readFileSync(path.join(dir, relPath))).digest('hex');
        }
      } catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
    }
  };
  walk('');
  return entries;
}

/** Names what differs between two snapshots, one path per line; empty when they are equal. */
export function snapshotDiff(before, after) {
  const lines = [];
  for (const p of Object.keys(before)) {
    if (!(p in after)) lines.push(`removed ${p}`);
    else if (before[p] !== after[p]) lines.push(`changed ${p}`);
  }
  for (const p of Object.keys(after)) if (!(p in before)) lines.push(`added ${p}`);
  return lines.join('\n');
}

const PAUSE = new Int32Array(new SharedArrayBuffer(4));

/**
 * Reads a file the app may be saving at that moment. A save moves the file aside for the time it takes to read it again (`store.rs`),
 * so a file that has gone while its aside copy is there is looked for again, for up to half a second. A file with no aside copy, or
 * one that stays aside, is missing.
 */
function readWhileSaved(dir, rel, encoding) {
  const file = path.join(dir, rel);
  const aside = `.${path.basename(file)}.vivarium-old-`;
  for (const until = Date.now() + 500; ; Atomics.wait(PAUSE, 0, 0, 5)) {
    try {
      return readFileSync(file, encoding);
    } catch (error) {
      if (error.code !== 'ENOENT' || Date.now() > until) throw error;
      // It may have come back between the two looks.
      const names = existsSync(path.dirname(file)) ? readdirSync(path.dirname(file)) : [];
      if (!names.some((name) => name.startsWith(aside) || name === path.basename(file))) throw error;
    }
  }
}

export function bytes(dir, rel) {
  return readWhileSaved(dir, rel);
}

/** When the file was last written, in milliseconds on the same clock as `Date.now()`: the save's own moment, whenever a slow reader notices it. */
export function writtenAt(dir, rel) {
  return statSync(path.join(dir, rel)).mtimeMs;
}

export function text(dir, rel) {
  return readWhileSaved(dir, rel, 'utf8');
}

export function listFolder(dir, rel) {
  return readdirSync(path.join(dir, rel)).sort();
}

const BOM = Buffer.from([0xef, 0xbb, 0xbf]);

/**
 * Splits a branch file into its byte order mark, its front matter (both `---` lines included) and its
 * body, keeping every byte, so tests can compare each part with what it was.
 */
export function splitBranch(buffer) {
  let offset = buffer.subarray(0, 3).equals(BOM) ? 3 : 0;
  const bom = buffer.subarray(0, offset);
  const rest = buffer.subarray(offset).toString('utf8');
  const open = /^---\r?\n/.exec(rest);
  if (!open) return { bom, frontMatter: '', body: rest };
  const close = /\r?\n---(\r?\n|$)/.exec(rest.slice(open[0].length));
  if (!close) return { bom, frontMatter: '', body: rest };
  const end = open[0].length + close.index + close[0].length;
  return { bom, frontMatter: rest.slice(0, end), body: rest.slice(end) };
}

/** The top-level `key: value` pairs of a front matter, with surrounding quotes and comments removed. */
export function frontMatterFields(frontMatter) {
  const fields = {};
  for (const line of frontMatter.split(/\r?\n/)) {
    const m = /^([A-Za-z0-9_-]+):\s*(.*?)\s*$/.exec(line);
    if (!m) continue;
    let value = m[2].replace(/\s+#.*$/, '');
    const quoted = /^"(.*)"$|^'(.*)'$/.exec(value);
    if (quoted) value = quoted[1] ?? quoted[2];
    fields[m[1]] = value;
  }
  return fields;
}

/** Replaces the last paragraph of a branch's body, as another program would, keeping every other byte. */
export function replaceLastParagraph(buffer, replacement) {
  const source = buffer.toString('utf8');
  const trailing = /(?:\r?\n)*$/.exec(source)[0];
  const content = source.slice(0, source.length - trailing.length);
  const separator = /\r?\n\r?\n(?![\s\S]*\r?\n\r?\n)/.exec(content);
  const start = separator ? separator.index + separator[0].length : 0;
  return Buffer.from(content.slice(0, start) + replacement + trailing, 'utf8');
}

/**
 * Gives Tidewater something to show in every view of «Vistas» (E161, E167): a place with a date and someone who knows it, for
 * Cronología and Descubrimientos, and a transcript, for Canon.
 */
export function giveViews(space) {
  const root = '---\ntype: Place\ntitle: El faro viejo\nx-vivarium-properties:\n  - { name: Encendido, holds: moment, values: [{ value: en otoño }] }\n  - { name: Quién lo sabe, holds: who-knows, values: [{ who: reader, value: knows }] }\n---\n';
  const files = [['tidewater/roots/places/faro-viejo.md', root], ['tidewater/canon/s1e1.md', '---\ntype: canon\ntitle: S1E1\n---\n\n# S1E1\n']];
  for (const [file, source] of files) {
    mkdirSync(path.dirname(path.join(space, file)), { recursive: true });
    writeFileSync(path.join(space, file), source);
  }
}
