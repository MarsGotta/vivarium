// The spelling's proof run on the simulator, reached only behind `EXPO_PUBLIC_E2E === '1'` (see Write.tsx). It asks the bridge, with
// iOS's own checker under it, what the Rust tests can only ask of a stand-in: which words of the open part are misspelt and where, the
// guesses for them, and that the author's dictionary and the work's ignored words take them off again through the engine's store. What
// it adds it takes away, so the space is left as it was found. The result is written to `spelling-proof.json` in the app's documents.
import { File, Paths } from 'expo-file-system';
import type { RefObject } from 'react';
import type { Space } from 'vivarium-bridge';
import type { SpellingCheck } from '@engine/bindings';

import type { EditorHandle } from '../editor/EditorView';
import { outcomeOf } from '../lib/review-bridge';

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

interface Run {
  readonly handle: RefObject<EditorHandle | null>;
  readonly space: ReturnType<typeof Space.open>;
  readonly work: string;
}

const checked = (reviewed: Parameters<typeof outcomeOf>[0]): SpellingCheck | string => {
  const out = outcomeOf<SpellingCheck>(reviewed);
  return out.kind === 'done' ? out.value : `${out.kind}: ${'detail' in out ? out.detail : ''}`;
};

const wordsOf = (check: SpellingCheck | string): string[] => (typeof check === 'string' ? [check] : check.results.flatMap((result) => result.ranges.map((range) => range.word)));

export async function runSpellingProof({ handle, space, work }: Run): Promise<void> {
  const result: Record<string, unknown> = { startedAt: new Date().toISOString() };
  try {
    while (!handle.current) await sleep(100);
    const page = handle.current;
    await sleep(2500);
    const { paragraphs } = await page.ask({ kind: 'spellParagraphs', whole: true });
    const body = JSON.stringify(paragraphs);
    result['paragraphs'] = paragraphs.length;

    const t0 = Date.now();
    const first = space.checkSpelling(work, body);
    result['checkMs'] = Date.now() - t0;
    const before = checked(first);
    result['check'] = before;
    result['marked'] = wordsOf(before);

    // The ranges are UTF-16 units of the paragraph's text, as the editor counts them: every range holds its word.
    if (typeof before !== 'string') {
      const text = new Map(paragraphs.map((paragraph) => [paragraph.id, paragraph.text]));
      result['rangesHoldTheirWords'] = before.results.every((one) => one.ranges.every((range) => (text.get(one.id) ?? '').slice(range.start, range.end) === range.word));
    }

    const guesses: Record<string, unknown> = {};
    for (const word of new Set(wordsOf(before))) guesses[word] = outcomeOf<string[]>(space.spellingSuggestions(word));
    result['suggestions'] = guesses;
    result['suggestionsForAWordThatIsRight'] = outcomeOf<string[]>(space.spellingSuggestions('muelle'));

    const [word] = wordsOf(before);
    if (word) {
      // Her own dictionary: the word is added through the store, is no longer marked, and goes out again.
      const added = outcomeOf(space.spellingSettings(JSON.stringify({ kind: 'add', word })));
      const afterAdd = checked(space.checkSpelling(work, body));
      result['addToDictionary'] = { added: added.kind, markedAfter: wordsOf(afterAdd), contextChanged: typeof before !== 'string' && typeof afterAdd !== 'string' && before.context !== afterAdd.context };
      outcomeOf(space.spellingSettings(JSON.stringify({ kind: 'remove', word })));
      // Ignored in this work: the work's own sidecar, and marked again after.
      const ignored = outcomeOf(space.ignoreSpelling(work, JSON.stringify({ kind: 'word', word })));
      result['ignoreInWork'] = { ignored: ignored.kind, markedAfter: wordsOf(checked(space.checkSpelling(work, body))) };
      outcomeOf(space.ignoreSpelling(work, JSON.stringify({ kind: 'restore', word })));
      result['markedAgain'] = wordsOf(checked(space.checkSpelling(work, body)));
    }
    result['targets'] = (await page.ask({ kind: 'spellTargets' })).targets.map((target) => target.word);
  } catch (error) {
    result['error'] = String(error);
  }
  const file = new File(Paths.document, 'spelling-proof.json');
  if (!file.exists) file.create();
  file.write(`${JSON.stringify(result, null, 2)}\n`);
}
