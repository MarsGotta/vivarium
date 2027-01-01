// The turn's proof run on the simulator, reached only behind `EXPO_PUBLIC_E2E === '1'` (see Write.tsx). With a part open it types into
// the text with the editor's own commands, selects a few words as a finger would, turns the window with the switch the screenshot builds
// hold their orientation with, types again in that layout and turns back, all before the save, and after each turn reads what the editor
// holds, what is selected and whether the screen still says the text is unsaved. On an iPhone a turn crosses the breakpoint between the
// tabs and the sidebar. Then it waits for the save and reads the file back through the bridge: every word she typed must be in it
// exactly once. The result is written to `rotate-proof.json` in the app's documents.
import { File, Paths } from 'expo-file-system';
import type { RefObject } from 'react';
import { Dimensions } from 'react-native';
import type { Space } from 'vivarium-bridge';

import type { EditorHandle } from '../editor/EditorView';
import { shellFor } from '../platform/layout';
import { chunkText, differingChunks } from './proof';
import type { PartSaver } from '../features/writing/saver';
import { note } from './note';
import { buildOrientation, hold, type HeldOrientation } from './orientation';
import { sameHeld, typedOnce, type Held } from './rotation';

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

interface Run {
  readonly handle: RefObject<EditorHandle | null>;
  readonly space: ReturnType<typeof Space.open>;
  readonly work: string;
  readonly part: string;
  readonly saver: RefObject<PartSaver | null>;
}

/** What the screen holds of her writing at one moment. */
async function held(page: EditorHandle, saver: PartSaver): Promise<Held> {
  const { edits, typed } = await page.edits();
  const asked = await page.ask({ kind: 'selection' });
  const { width, height } = Dimensions.get('window');
  return { edits: JSON.stringify(edits), typed, selection: asked.selection ? JSON.stringify(asked.selection) : null, state: saver.state, window: { width, height }, shell: shellFor(width) };
}

async function until(done: () => boolean, ms: number): Promise<number | null> {
  const start = Date.now();
  while (Date.now() - start < ms) {
    if (done()) return Date.now() - start;
    await sleep(50);
  }
  return null;
}

/** The whole saved file as text, chunk by chunk. */
function savedText(bytes: ArrayBuffer): string {
  const chunks: string[] = [];
  for (let at = 0; ; at += 1) {
    const chunk = chunkText(bytes, at);
    if (chunk === null) break;
    chunks.push(chunk);
  }
  return chunks.join('\n\n');
}

interface Step {
  readonly page: EditorHandle;
  readonly saver: PartSaver;
  readonly index: number;
}

/** Types `text` at the end of the block, as one step of her typing, then selects its first four characters again. */
async function typeAndSelect({ page, saver, index }: Step, text: string): Promise<void> {
  const typed = (await page.edits()).typed;
  page.send({ type: 'typeAtEnd', index, text });
  await until(() => saver.state === 'unsaved', 3000);
  while ((await page.edits()).typed === typed) await sleep(50);
  page.send({ type: 'selectText', index, from: 0, to: 4 });
  await sleep(100);
}

/**
 * She types, the window turns, she types again in the other layout, and it turns back, all well inside the two seconds before the
 * save: after each turn the screen must hold exactly what it held before it. On an iPhone a turn crosses the shell's breakpoint.
 */
async function turns(step: Step, words: readonly [string, string]): Promise<Record<string, unknown>> {
  const home: HeldOrientation = buildOrientation ?? 'landscape';
  const away: HeldOrientation = home === 'landscape' ? 'portrait' : 'landscape';
  await typeAndSelect(step, words[0]);
  const before = await held(step.page, step.saver);
  const awayMs = await hold(away);
  await sleep(200);
  const turned = await held(step.page, step.saver);
  await typeAndSelect(step, words[1]);
  const typedTurned = await held(step.page, step.saver);
  const backMs = await hold(home);
  await sleep(200);
  const back = await held(step.page, step.saver);
  return {
    before,
    turned,
    typedTurned,
    back,
    awayMs,
    backMs,
    crossed: before.shell !== turned.shell && turned.shell !== back.shell,
    keptOnTurning: sameHeld(before, turned),
    keptOnReturning: sameHeld(typedTurned, back),
    unsavedThroughout: [before, turned, typedTurned, back].every((one) => one.state === 'unsaved'),
  };
}

export async function runRotateProof({ handle, space, work, part, saver }: Run): Promise<void> {
  const result: Record<string, unknown> = { startedAt: new Date().toISOString() };
  try {
    while (!handle.current || !saver.current) await sleep(100);
    await sleep(1500);
    const page = handle.current;
    const before = space.documentBytes(work, part);
    const blocks = JSON.parse(space.openPart(work, part).blocksJson) as { kind: string }[];
    const index = Math.max(0, blocks.findIndex((block) => block.kind === 'paragraph'));
    // Words no file holds yet, so the saved text can be searched for each of them.
    const stamp = String(Date.now() % 1000000);
    const words = [` despacio${stamp}`, ` y luego${stamp}`] as const;
    result['typed'] = words;
    Object.assign(result, await turns({ page, saver: saver.current, index }, words));
    // The save she would have had without turning: every word she typed exactly once, and nothing else of the file changed.
    result['savedAfterMs'] = await until(() => saver.current?.state === 'saved', 15000);
    const after = space.documentBytes(work, part);
    const changed = differingChunks(before, after);
    result['changedChunks'] = changed;
    result['chunkAfter'] = changed.map((at) => chunkText(after, at));
    result['bytesAdded'] = after.byteLength - before.byteLength;
    result['typedOnce'] = typedOnce(savedText(after), words);
    // A last turn held a few seconds, for the journey to take a picture of the part in the other layout (`rotate-turned.json` says when).
    await hold(buildOrientation === 'portrait' ? 'landscape' : 'portrait');
    await sleep(600);
    note('rotate-turned.json', { window: Dimensions.get('window') });
    await sleep(4000);
    await hold(buildOrientation ?? 'landscape');
  } catch (error) {
    result['error'] = String(error);
  }
  const file = new File(Paths.document, 'rotate-proof.json');
  if (!file.exists) file.create();
  file.write(`${JSON.stringify(result, null, 2)}\n`);
}
