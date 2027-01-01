/**
 * @jest-environment jsdom
 *
 * The engine names the blocks of a part by their place each time it opens it, and what she typed since is in the page with the
 * names of before. The page takes the new names and keeps her text: what it sends next is composed by the engine's own code (the
 * `editor_blocks` example) over the file as it is.
 */
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import type { Block } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { FromEditor } from '../../editor-web/protocol';

const TOOL = join(__dirname, '..', '..', '..', 'target', 'debug', 'examples', 'editor_blocks');
const scratch = mkdtempSync(join(tmpdir(), 'vv-names-'));
afterAll(() => rmSync(scratch, { recursive: true }));

const HEAD = '---\ntype: Branch\nx-vivarium-level: part\ntitle: La marea\n---\n\n';
const fileOf = (...paragraphs: string[]): string => {
  const file = join(scratch, 'part.md');
  writeFileSync(file, `${HEAD}${paragraphs.join('\n\n')}\n`);
  return file;
};
const blocksOf = (file: string): Block[] => JSON.parse(execFileSync(TOOL, ['blocks', file]).toString('utf8')) as Block[];

/** The paragraphs of the file once the engine has saved over it what the page holds. */
function saved(file: string): string[] {
  const edits = join(scratch, 'edits.json');
  writeFileSync(edits, JSON.stringify(host.editor.edits()));
  const text = execFileSync(TOOL, ['compose', file, edits]).toString('utf8');
  expect(text.startsWith(HEAD)).toBe(true);
  return text.slice(HEAD.length).trimEnd().split('\n\n');
}

let host: EditorHost;
const posted: FromEditor[] = [];
function open(file: string): void {
  document.body.innerHTML = '<div id="editor"></div>';
  host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
  host.receive({ type: 'load', text: 1, blocks: blocksOf(file), verse: false });
}
const type = (index: number, text: string) => host.receive({ type: 'typeAtEnd', index, text });
/** Presses Enter at the end of a paragraph and writes another under it. */
function add(index: number, text: string): void {
  type(index, 'x');
  host.editor.change(host.editor.held().tr.delete(host.editor.held().selection.from - 2, host.editor.held().selection.from));
  host.editor.change(host.editor.held().tr.split(host.editor.held().selection.from));
  host.editor.writing.dictation(text);
}
afterEach(() => host.destroy());

const NOTE = '<!-- la hora de la bajamar está por mirar -->';

describe('a part the engine opened again while she writes in it', () => {
  it('saves her text over it, and every paragraph she did not touch keeps its bytes', () => {
    open(fileOf('Nora bajó del *faro*.', 'Iris _dormía_.', NOTE, 'Theo contó los barcos.'));
    add(0, 'Hacía frío.');
    // That much was saved, and the engine opened the file again: every block after the new one has another name.
    const again = fileOf('Nora bajó del *faro*.', 'Hacía frío.', 'Iris _dormía_.', NOTE, 'Theo contó los barcos.');
    type(4, 'Faltaba uno.');
    host.receive({ type: 'renumber', blocks: blocksOf(again) });
    expect(saved(again)).toEqual(['Nora bajó del *faro*.', 'Hacía frío.', 'Iris _dormía_.', NOTE, 'Theo contó los barcos. Faltaba uno.']);
  });

  it('puts her text whole over a file another hand changed', () => {
    open(fileOf('Nora bajó del faro.', '***\n<!-- scene: noche -->', 'Iris dormía.', NOTE, 'Theo contó los barcos.'));
    type(2, 'Soñaba.');
    const theirs = fileOf('Nora subió al faro.', '<!-- otra nota -->', 'Theo contó los barcos.');
    host.receive({ type: 'renumber', blocks: blocksOf(theirs) });
    expect(saved(theirs)).toEqual(['Nora bajó del faro.', '***\n<!-- scene: noche -->', 'Iris dormía. Soñaba.', NOTE, 'Theo contó los barcos.']);
  });

  it('takes back with undo a paragraph she had deleted, though its name is by now that of the block after it', () => {
    open(fileOf('Nora bajó del *faro*.', 'Iris dormía.', NOTE, 'Theo contó los barcos.'));
    const { doc, tr } = host.editor.held();
    const from = doc.child(0).nodeSize;
    host.editor.change(tr.delete(from, from + doc.child(1).nodeSize));
    const again = fileOf('Nora bajó del *faro*.', NOTE, 'Theo contó los barcos.');
    host.receive({ type: 'renumber', blocks: blocksOf(again) });
    host.editor.stepHistory(false);
    expect(saved(again)).toEqual(['Nora bajó del *faro*.', 'Iris dormía.', NOTE, 'Theo contó los barcos.']);
  });

  it('leaves a block its name when it is copied, and the copy takes another', () => {
    open(fileOf('Nora bajó del faro.', 'Iris dormía.'));
    const names = () => host.editor.held().doc.children.map((block) => block.attrs['blockId'] as string);
    const [first, second] = names();
    const { doc, tr } = host.editor.held();
    host.editor.change(tr.insert(doc.child(0).nodeSize, doc.child(0)));
    expect([names()[0], names()[2], new Set(names()).size]).toEqual([first, second, 3]);
  });

  it('is no edit of hers: the caret and what she can undo stay as they were', () => {
    open(fileOf('Nora bajó del faro.', 'Iris dormía.'));
    type(1, 'Soñaba.');
    const before = { typed: host.editor.typedCount(), undo: host.editor.undoDepth(), caret: host.editor.held().selection.from };
    posted.length = 0;
    host.receive({ type: 'renumber', blocks: blocksOf(fileOf('Hacía frío.', 'Nora bajó del faro.', 'Iris dormía.')) });
    expect(posted).toEqual([]);
    expect({ typed: host.editor.typedCount(), undo: host.editor.undoDepth(), caret: host.editor.held().selection.from }).toEqual(before);
    host.editor.stepHistory(false);
    expect(host.editor.texts()).toEqual(['Nora bajó del faro.', 'Iris dormía.']);
  });
});

describe('words she was writing, given back to the page', () => {
  it('shows her text and saves it over the file as it is', () => {
    const file = fileOf('Nora bajó del *faro*.', NOTE, 'Iris _dormía_.');
    const hers = blocksOf(fileOf('Nora bajó del *faro*.', 'Hacía frío.', NOTE, 'Iris _dormía_ todavía.'));
    open(file);
    host.receive({ type: 'load', text: 2, blocks: hers, verse: false, over: blocksOf(fileOf('Nora bajó del *faro*.', NOTE, 'Iris _dormía_.')) });
    expect(host.editor.texts()).toEqual(['Nora bajó del faro.', 'Hacía frío.', NOTE, 'Iris dormía todavía.']);
    expect(saved(file)).toEqual(['Nora bajó del *faro*.', 'Hacía frío.', NOTE, 'Iris _dormía_ todavía.']);
  });

  it('says which text it has with each answer, and keeps saying the last one when it cannot take another', () => {
    const answer = () => {
      posted.length = 0;
      host.receive({ type: 'request', request: 1 });
      return posted.find((message) => message.type === 'edits');
    };
    const file = fileOf('Nora bajó del faro.');
    open(file);
    expect(answer()).toMatchObject({ text: 1, request: 1 });
    host.receive({ type: 'follow', text: 2, blocks: blocksOf(file) });
    expect(answer()).toMatchObject({ text: 2 });
    host.receive({ type: 'load', text: 3, blocks: [{ kind: 'rich', id: 'b0', node: { type: 'nothing the page knows' } } as never], verse: false });
    expect(answer()).toMatchObject({ text: 2 });
  });
});
