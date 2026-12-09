// Byte-level expectations for branch files, and a seeded generator for property variations.
import assert from 'node:assert/strict';
import { splitBranch } from './space.mjs';

/** A small deterministic generator (mulberry32): the same seed always gives the same inputs. */
export function seeded(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    next,
    pick: (list) => list[Math.floor(next() * list.length)],
    shuffle: (list) => {
      const out = [...list];
      for (let i = out.length - 1; i > 0; i--) {
        const j = Math.floor(next() * (i + 1));
        [out[i], out[j]] = [out[j], out[i]];
      }
      return out;
    },
  };
}

/** Where `paragraph` (its exact bytes, in the file's own normalization) sits in `buffer`. */
export function locate(buffer, paragraph) {
  const needle = Buffer.from(paragraph, 'utf8');
  const start = buffer.indexOf(needle);
  assert.notEqual(start, -1, `the fixture holds no paragraph "${paragraph}"`);
  assert.equal(buffer.indexOf(needle, start + 1), -1, `the fixture holds "${paragraph}" twice`);
  return { start, end: start + needle.length };
}

/** The original bytes with `text` inserted just before the last character of `paragraph`. */
export function insertBeforeLastChar(buffer, paragraph, text) {
  const { end } = locate(buffer, paragraph);
  const last = Buffer.from([...paragraph].pop(), 'utf8').length;
  return Buffer.concat([buffer.subarray(0, end - last), Buffer.from(text, 'utf8'), buffer.subarray(end - last)]);
}

/** The original bytes with `text` inserted right after the first `anchor` (which must be unique in the file). */
export function insertAfterText(buffer, anchor, text) {
  const { end } = locate(buffer, anchor);
  return Buffer.concat([buffer.subarray(0, end), Buffer.from(text, 'utf8'), buffer.subarray(end)]);
}

/** The original bytes with `text` appended at the end of `paragraph`. */
export function appendTo(buffer, paragraph, text) {
  const { end } = locate(buffer, paragraph);
  return Buffer.concat([buffer.subarray(0, end), Buffer.from(text, 'utf8'), buffer.subarray(end)]);
}

const show = (b) => JSON.stringify(b.toString('utf8'));

/** Says, in words, where two versions of a branch file first differ: BOM, front matter, which body line, ending. */
export function explainDifference(expected, actual) {
  if (expected.equals(actual)) return 'no difference';
  const e = splitBranch(expected);
  const a = splitBranch(actual);
  if (!e.bom.equals(a.bom)) return `the byte order mark changed (${e.bom.length} → ${a.bom.length} bytes)`;
  if (e.frontMatter !== a.frontMatter) return `the front matter changed:\n  was ${JSON.stringify(e.frontMatter)}\n  now ${JSON.stringify(a.frontMatter)}`;
  const el = e.body.split('\n');
  const al = a.body.split('\n');
  for (let i = 0; i < Math.max(el.length, al.length); i++) {
    if (el[i] !== al[i]) {
      return `body line ${i + 1} differs:\n  expected ${JSON.stringify(el[i])}\n  found    ${JSON.stringify(al[i])}`;
    }
  }
  return `the files differ in bytes only: expected ${show(expected)}, found ${show(actual)}`;
}

/** Asserts two buffers are byte for byte equal, naming the first difference. */
export function assertSameBytes(actual, expected, what) {
  assert.ok(actual.equals(expected), `${what}: ${explainDifference(expected, actual)}`);
}
