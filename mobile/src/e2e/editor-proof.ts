// The editor's proof run on the simulator, reached only behind `EXPO_PUBLIC_E2E === '1'` (see Write.tsx). It does what the Jest
// test does in jsdom, but in the real WebView: the page loads each document, returns it with no edit, takes one deliberate edit, and
// the engine composes the Markdown from what came back. The result is written to `editor-proof.json` in the app's documents.
// Nothing of the author space is written.
import { File, Paths } from 'expo-file-system';
import type { RefObject } from 'react';
import { composeMarkdown, markdownBlocks } from 'vivarium-bridge';

import type { EditorHandle } from '../editor/EditorView';
import corpus from '../generated/editor-corpus.json';
import type { Block, BlockEdit } from '../model/blocks';
import { chunkText, differingChunks, sameBytes, utf8Bytes } from '../model/proof';

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const compose = (bytes: ArrayBuffer, edits: BlockEdit[]): ArrayBuffer => composeMarkdown(bytes, false, JSON.stringify(edits));
const blocksOf = (bytes: ArrayBuffer): Block[] => JSON.parse(markdownBlocks(bytes, false)) as Block[];

interface Run {
  readonly handle: RefObject<EditorHandle | null>;
  /** The open part, as its file's bytes. */
  readonly source: ArrayBuffer;
}

/** A document loaded in the page and returned with no edit: whether the engine composes the very same bytes. */
async function noEdit(page: EditorHandle, bytes: ArrayBuffer): Promise<boolean> {
  await page.load(blocksOf(bytes));
  const { edits } = await page.edits();
  return sameBytes(compose(bytes, edits), bytes);
}

export async function runProof({ handle, source }: Run): Promise<void> {
  const result: Record<string, unknown> = { startedAt: new Date().toISOString(), openBytes: source.byteLength };
  try {
    while (!handle.current) await sleep(100);
    const page = handle.current;
    await sleep(1500);

    // 1. The part that is open: no edit, then one deliberate edit at the end of its last block.
    const t0 = Date.now();
    const first = await page.edits();
    result['openNoEditRoundTripMs'] = Date.now() - t0;
    result['openNoEditIdentical'] = sameBytes(compose(source, first.edits), source);
    page.send({ type: 'typeAtEnd', index: Math.max(0, first.edits.length - 1), text: 'despacio' });
    await sleep(800);
    const second = await page.edits();
    const edited = compose(source, second.edits);
    result['openTyped'] = second.typed;
    result['openEditBytesAdded'] = edited.byteLength - source.byteLength;
    const changed = differingChunks(source, edited);
    result['openEditChangedChunks'] = changed;
    result['openEditedChunk'] = changed.map((at) => chunkText(edited, at));

    // 2. Every document of the desktop's round-trip corpus, in the WebView, with no edit.
    const identical: Record<string, boolean> = {};
    for (const name of Object.keys(corpus).sort()) identical[name] = await noEdit(page, utf8Bytes((corpus as Record<string, string>)[name] as string));
    result['corpusDocuments'] = Object.keys(identical).length;
    result['corpusIdentical'] = Object.values(identical).filter(Boolean).length;
    result['corpusDetail'] = identical;

    // 3. A long part: 2000 paragraphs, loaded, returned and composed, with the times the phone sees.
    const paragraph = (n: number) => `Nora subió la cuesta ${n} veces con el farol, y cada vez el viento le quitó una palabra distinta de la boca, sin que nadie de la aldea lo notara jamás.`;
    const long = utf8Bytes(`---\ntype: Branch\nx-vivarium-level: part\ntitle: Larga\n---\n\n${Array.from({ length: 2000 }, (_unused, n) => paragraph(n)).join('\n\n')}\n`);
    const blocks = blocksOf(long);
    const l0 = Date.now();
    await page.load(blocks);
    const l1 = Date.now();
    const back = await page.edits();
    const l2 = Date.now();
    const same = sameBytes(compose(long, back.edits), long);
    const l3 = Date.now();
    page.send({ type: 'typeAtEnd', index: 1999, text: 'fin' });
    await sleep(600);
    const l4 = Date.now();
    const tail = await page.edits();
    const l5 = Date.now();
    result['long'] = { blocks: blocks.length, bytes: long.byteLength, loadMs: l1 - l0, edits: l2 - l1, composeMs: l3 - l2, identical: same, typeThenRequestMs: l5 - l4, editsAfterType: tail.edits.length };
    await page.load(blocksOf(source));
  } catch (error) {
    result['error'] = String(error);
  }
  const file = new File(Paths.document, 'editor-proof.json');
  if (!file.exists) file.create();
  file.write(`${JSON.stringify(result, null, 2)}\n`);
}
