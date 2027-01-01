// The save's proof run on the simulator, reached only behind `EXPO_PUBLIC_E2E === '1'` (see Write.tsx). It edits the open part with the
// editor's own commands (the same transaction a key press makes), waits for the screen to say «Guardado», reads the file back through
// the bridge and shows which bytes changed; then it records a version and names one, and lists the snapshots. The result is written
// to `save-proof.json` in the app's documents.
import { File, Paths } from 'expo-file-system';
import type { RefObject } from 'react';

import type { EditorHandle } from '../editor/EditorView';
import type { Space } from 'vivarium-bridge';
import type { PartSaver } from '../features/writing/saver';
import { chunkText, differingChunks, sameBytes } from './proof';

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

interface Run {
  readonly handle: RefObject<EditorHandle | null>;
  readonly space: ReturnType<typeof Space.open>;
  readonly work: string;
  readonly part: string;
  readonly saver: RefObject<PartSaver | null>;
}

async function until(done: () => boolean, ms: number): Promise<number | null> {
  const start = Date.now();
  while (Date.now() - start < ms) {
    if (done()) return Date.now() - start;
    await sleep(50);
  }
  return null;
}

export async function runSaveProof({ handle, space, work, part, saver }: Run): Promise<void> {
  const result: Record<string, unknown> = { startedAt: new Date().toISOString() };
  try {
    while (!handle.current || !saver.current) await sleep(100);
    await sleep(1500);
    const before = space.documentBytes(work, part);
    result['beforeBytes'] = before.byteLength;
    const blocks = JSON.parse(space.openPart(work, part).blocksJson) as { kind: string }[];
    const index = Math.max(0, blocks.findIndex((block) => block.kind === 'paragraph'));
    result['stateBefore'] = saver.current.state;

    handle.current.send({ type: 'typeAtEnd', index, text: ' despacio' });
    result['unsavedAfterMs'] = await until(() => saver.current?.state === 'unsaved', 3000);
    const typedAt = Date.now();
    result['savedAfterMs'] = await until(() => saver.current?.state === 'saved', 15000);
    result['savedSinceTypingMs'] = Date.now() - typedAt;
    result['stateAfter'] = saver.current.state;

    const after = space.documentBytes(work, part);
    result['afterBytes'] = after.byteLength;
    result['bytesAdded'] = after.byteLength - before.byteLength;
    result['identicalToBefore'] = sameBytes(before, after);
    const changed = differingChunks(before, after);
    result['changedChunks'] = changed;
    result['chunkBefore'] = changed.map((at) => chunkText(before, at));
    result['chunkAfter'] = changed.map((at) => chunkText(after, at));
    result['readingMinutes'] = saver.current.readingMinutes;
    result['revision'] = saver.current.revision;

    // The pause is five minutes: the proof asks for the version the Mac records when the app goes away.
    space.recordVersion();
    result['versionsAfterRecord'] = space.partVersions(work, part);
    result['named'] = space.saveNamedVersion(work, part, 'Prueba de guardado');
    result['versionsAfterNamed'] = space.partVersions(work, part);
    result['phoneBase'] = space.phoneBase();
  } catch (error) {
    result['error'] = String(error);
  }
  const file = new File(Paths.document, 'save-proof.json');
  if (!file.exists) file.create();
  file.write(`${JSON.stringify(result, null, 2)}\n`);
}
