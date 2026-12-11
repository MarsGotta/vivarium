// The prepared space the publish-facts checks share: part 2 as the mark-published brief describes it, with the
// work's roots, where the root «Las cartas» names part 2 (and not part 1) as where it is known from and its source.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { LEAVES } from './publish.mjs';
import { PART_2 } from './paths.mjs';
import { ROOTS } from './roots.mjs';
import { git, makeSpace } from './space.mjs';

const PART_1 = 'part-1.md';
const LETTERS = `${ROOTS}/secrets/letters.md`;

/**
 * A clean git repository whose part 2 is the 410-word draft and whose roots say what comes from it:
 * `extra` more roots take part 2 as their source, so that many more facts come from it.
 */
export function makeFactsSpace({ facts = true, extra = 0, comments = null } = {}) {
  const dir = makeSpace({ additions: [['mark-published/part-2.md', PART_2], ['roots', ROOTS]], gitRepo: false });
  if (facts) {
    const letters = path.join(dir, LETTERS);
    writeFileSync(letters, readFileSync(letters, 'utf8').replaceAll(PART_1, 'part-2.md'));
  }
  for (let index = 1; index <= extra; index += 1) {
    writeFileSync(path.join(dir, `${ROOTS}/objects/found-${index}.md`),
      `---\ntype: Object\ntitle: Hallazgo ${index}\nsources:\n  - resource: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md\n---\n\nUn hallazgo.\n`);
  }
  if (comments) {
    mkdirSync(path.dirname(path.join(dir, LEAVES)), { recursive: true });
    writeFileSync(path.join(dir, LEAVES), `${JSON.stringify(comments, null, 2)}\n`);
  }
  git(dir, 'init', '-q', '-b', 'main');
  git(dir, 'add', '-A');
  git(dir, 'commit', '-q', '-m', 'Prepared space');
  return dir;
}
