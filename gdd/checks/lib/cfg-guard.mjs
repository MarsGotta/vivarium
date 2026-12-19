// Reads Rust source, without compiling it, and says whether each mention of a name sits under
// #[cfg(debug_assertions)]: the code that only debug builds hold. The release gate (gdd/checks/release.sh)
// asks it where the debug-only settings are read, so that the app the author installs never reads them.
//
// Usage: node gdd/checks/lib/cfg-guard.mjs [--require-one] <name>[,<name>...] <file or folder>...
//   Prints one line `<file>:<line>: <name>` for each mention outside a guard.
//   Exit 0: every mention is under a guard (with --require-one, there is at least one mention);
//   1: some mention is outside a guard; 2: --require-one and nothing mentions the name; 3: nothing to read.
//
// A mention counts when it is in code or in a string (a name in a comment is not a mention). It is under
// a guard when the item or statement that holds it, or any block around it, carries a #[cfg(...)] whose
// condition needs debug_assertions (debug_assertions, all(debug_assertions, ...), any(...) of those; never
// not(debug_assertions)), or the file has #![cfg(...)] on top, or the file is a module declared
// (`mod name;`) under such a guard. A runtime `cfg!(debug_assertions)` is not a guard: the code is still
// compiled into the release build.
import { existsSync, readdirSync, realpathSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const CODE = 0;
const STRING = 1;
const COMMENT = 2;

/** Marks each character of the source as code, as part of a string or character literal, or as a comment. */
function classify(src) {
  const n = src.length;
  const kind = new Uint8Array(n);
  const word = (ch) => ch !== undefined && /[A-Za-z0-9_]/.test(ch);
  let i = 0;
  while (i < n) {
    const c = src[i];
    const d = src[i + 1];
    if (c === '/' && d === '/') {
      let j = src.indexOf('\n', i);
      if (j < 0) j = n;
      kind.fill(COMMENT, i, j);
      i = j;
    } else if (c === '/' && d === '*') {
      let depth = 1;
      let j = i + 2;
      while (j < n && depth > 0) {
        if (src[j] === '/' && src[j + 1] === '*') {
          depth++;
          j += 2;
        } else if (src[j] === '*' && src[j + 1] === '/') {
          depth--;
          j += 2;
        } else j++;
      }
      kind.fill(COMMENT, i, j);
      i = j;
    } else if ((c === 'r' || (c === 'b' && d === 'r')) && !word(src[i - 1]) && /^b?r#*"/.test(src.slice(i, i + 12))) {
      let j = i + (c === 'b' ? 2 : 1);
      let hashes = 0;
      while (src[j] === '#') {
        hashes++;
        j++;
      }
      const end = src.indexOf(`"${'#'.repeat(hashes)}`, j + 1);
      const stop = end < 0 ? n : end + 1 + hashes;
      kind.fill(STRING, i, stop);
      i = stop;
    } else if (c === '"') {
      let j = i + 1;
      while (j < n && src[j] !== '"') j += src[j] === '\\' ? 2 : 1;
      kind.fill(STRING, i, Math.min(j + 1, n));
      i = j + 1;
    } else if (c === "'") {
      if (d === '\\') {
        let j = i + 3;
        while (j < n && src[j] !== "'" && src[j] !== '\n') j++;
        kind.fill(STRING, i, Math.min(j + 1, n));
        i = j + 1;
      } else if (src[i + 2] === "'") {
        kind.fill(STRING, i, i + 3);
        i += 3;
      } else i++; // a lifetime
    } else i++;
  }
  return kind;
}

/** The source with comments and the insides of literals blanked (line breaks kept), for reading its structure. */
function blank(src, kind) {
  let out = '';
  for (let i = 0; i < src.length; i++) out += kind[i] !== CODE && src[i] !== '\n' ? ' ' : src[i];
  return out;
}

const splitTop = (text) => {
  const parts = [];
  let depth = 0;
  let from = 0;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === '(') depth++;
    else if (text[i] === ')') depth--;
    else if (text[i] === ',' && depth === 0) {
      parts.push(text.slice(from, i));
      from = i + 1;
    }
  }
  parts.push(text.slice(from));
  return parts.map((p) => p.trim()).filter(Boolean);
};

/** Whether a cfg condition holds only when debug_assertions does. */
function needsDebug(condition) {
  const c = condition.trim();
  if (c === 'debug_assertions') return true;
  const m = /^(all|any|not)\s*\(([\s\S]*)\)$/.exec(c);
  if (!m) return false;
  const args = splitTop(m[2]);
  if (m[1] === 'all') return args.some(needsDebug);
  if (m[1] === 'any') return args.length > 0 && args.every(needsDebug);
  return false;
}

/** The conditions of the #[cfg(...)] and #![cfg(...)] attributes written in `text`. */
function cfgConditions(text) {
  const found = [];
  const re = /#\s*!?\s*\[\s*cfg\s*\(/g;
  let m;
  while ((m = re.exec(text))) {
    let depth = 1;
    let j = re.lastIndex;
    while (j < text.length && depth > 0) {
      if (text[j] === '(') depth++;
      else if (text[j] === ')') depth--;
      j++;
    }
    found.push(text.slice(re.lastIndex, j - 1));
  }
  return found;
}

const guardsDebug = (text) => cfgConditions(text).some(needsDebug);

/** The text that introduces each block around `offset`, and the start of the statement that holds it. */
function surroundings(blanked, offset) {
  const headers = [];
  let boundary = 0;
  for (let i = 0; i < offset; i++) {
    const c = blanked[i];
    if (c === '{') {
      headers.push(blanked.slice(boundary, i));
      boundary = i + 1;
    } else if (c === '}') {
      headers.pop();
      boundary = i + 1;
    } else if (c === ';') boundary = i + 1;
  }
  return [...headers, blanked.slice(boundary, offset)];
}

const cache = new Map();
function read(file) {
  if (!cache.has(file)) {
    const src = readFileSync(file, 'utf8');
    const kind = classify(src);
    cache.set(file, { src, kind, blanked: blank(src, kind) });
  }
  return cache.get(file);
}

/** The files that may declare `file` as a module, with the module's name. */
function declarers(file) {
  const dir = path.dirname(file);
  const stem = path.basename(file, '.rs');
  const out = [];
  if (stem === 'mod') {
    for (const name of ['mod.rs', 'main.rs', 'lib.rs']) out.push({ file: path.join(path.dirname(dir), name), name: path.basename(dir) });
    out.push({ file: `${dir}.rs`, name: stem });
    out.push({ file: path.join(path.dirname(dir), `${path.basename(dir)}.rs`), name: path.basename(dir) });
  } else if (stem !== 'main' && stem !== 'lib') {
    for (const name of ['mod.rs', 'main.rs', 'lib.rs']) out.push({ file: path.join(dir, name), name: stem });
    out.push({ file: `${dir}.rs`, name: stem });
  }
  return out.filter((d) => d.file !== file && existsSync(d.file));
}

const seen = new Set();
/** Whether the whole file is compiled only into debug builds. */
function fileGuarded(file) {
  if (seen.has(file)) return false;
  seen.add(file);
  try {
    const { blanked } = read(file);
    const top = /^\s*((?:#!\s*\[[^\]]*\]\s*)*)/.exec(blanked)[1];
    if (guardsDebug(top)) return true;
    for (const parent of declarers(file)) {
      const { blanked: text } = read(parent.file);
      const declaration = new RegExp(`\\bmod\\s+${parent.name}\\s*;`).exec(text);
      if (declaration && (surroundings(text, declaration.index).some(guardsDebug) || fileGuarded(parent.file))) return true;
    }
    return false;
  } finally {
    seen.delete(file);
  }
}

function filesUnder(target) {
  if (!existsSync(target)) return [];
  if (statSync(target).isFile()) return target.endsWith('.rs') ? [target] : [];
  const out = [];
  for (const entry of readdirSync(target, { withFileTypes: true })) {
    if (['target', 'node_modules', '.git', 'gen'].includes(entry.name)) continue;
    out.push(...filesUnder(path.join(target, entry.name)));
  }
  return out.sort();
}

/** Every mention of `names` in `file`, with whether it is under a guard. */
export function mentions(file, names) {
  const { src, kind, blanked } = read(file);
  const guardedFile = fileGuarded(file);
  const found = [];
  for (const name of names) {
    for (let at = src.indexOf(name); at >= 0; at = src.indexOf(name, at + 1)) {
      if (kind[at] === COMMENT) continue;
      const line = src.slice(0, at).split('\n').length;
      found.push({ file, line, name, guarded: guardedFile || surroundings(blanked, at).some(guardsDebug) });
    }
  }
  return found.sort((a, b) => a.line - b.line);
}

function main(argv) {
  const requireOne = argv[0] === '--require-one';
  const [names, ...targets] = requireOne ? argv.slice(1) : argv;
  if (!names || targets.length === 0) {
    console.error('usage: node cfg-guard.mjs [--require-one] <name>[,<name>...] <file or folder>...');
    return 3;
  }
  const files = targets.flatMap(filesUnder);
  if (files.length === 0) {
    console.error(`cfg-guard: no Rust source under ${targets.join(', ')}`);
    return 3;
  }
  const all = files.flatMap((file) => mentions(file, names.split(',')));
  const outside = all.filter((m) => !m.guarded);
  for (const m of outside) console.log(`${m.file}:${m.line}: ${m.name}`);
  if (outside.length > 0) return 1;
  if (requireOne && all.length === 0) return 2;
  return 0;
}

if (process.argv[1] && realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url))) {
  process.exitCode = main(process.argv.slice(2));
}
