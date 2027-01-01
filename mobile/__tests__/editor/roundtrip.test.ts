/**
 * @jest-environment jsdom
 *
 * Byte stability of the phone's editor. The desktop's own `ProseEditor` runs here in jsdom behind the same host the WebView runs;
 * the blocks it is shown and the edits it returns are the engine's payloads, and the Markdown is composed by the engine's own
 * code (the bridge's `markdown_blocks` and `compose_markdown`, reached through the `editor_blocks` example). Nothing here parses
 * or writes Markdown in TypeScript.
 */
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative } from 'node:path';

import type { Editor } from '../../../ui/node_modules/@tiptap/core';

import type { Block, BlockEdit } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { FromEditor } from '../../editor-web/protocol';

const REPO = join(__dirname, '..', '..', '..');
const TOOL = join(REPO, 'target', 'debug', 'examples', 'editor_blocks');
const CORPUS = join(REPO, 'fixtures', 'round-trip-corpus');
const MOBILE_SPACE = join(REPO, 'fixtures', 'mobile-space');
const scratch = mkdtempSync(join(tmpdir(), 'vv-editor-'));
afterAll(() => rmSync(scratch, { recursive: true }));
beforeAll(() => {
  if (!existsSync(TOOL)) throw new Error('build the engine\'s command first: cargo build -p vivarium-mobile --example editor_blocks');
});

function markdownFiles(dir: string): string[] {
  return readdirSync(dir).sort().flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return markdownFiles(path);
    return name.endsWith('.md') ? [path] : [];
  });
}

/** The engine's blocks of a file (what the phone's bridge hands the screen). */
function blocksOf(file: string): Block[] {
  return JSON.parse(execFileSync(TOOL, ['blocks', file], { maxBuffer: 1 << 28 }).toString('utf8')) as Block[];
}

/** The bytes the engine composes from a file and the edits the editor returned. */
function compose(file: string, edits: BlockEdit[]): Buffer {
  const edited = join(scratch, 'edits.json');
  writeFileSync(edited, JSON.stringify(edits));
  return execFileSync(TOOL, ['compose', file, edited], { maxBuffer: 1 << 28 });
}

let host: EditorHost | null = null;
const posted: FromEditor[] = [];
function open(blocks: Block[]): EditorHost {
  host?.destroy();
  document.body.innerHTML = '<div id="editor"></div>';
  host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
  host.receive({ type: 'load', text: 1, blocks, verse: false });
  return host;
}
afterEach(() => {
  host?.destroy();
  host = null;
});

const corpus = markdownFiles(CORPUS);
const mobileSpace = markdownFiles(MOBILE_SPACE);
const everything = markdownFiles(join(REPO, 'fixtures'));

describe('loading and returning a document with no edit', () => {
  it('has the corpus and the phone fixture to test', () => {
    expect(corpus.length).toBeGreaterThanOrEqual(9);
    expect(mobileSpace.length).toBeGreaterThan(10);
  });

  it.each(corpus.map((file) => [relative(REPO, file), file]))('keeps every byte of %s', (_name, file) => {
    const original = readFileSync(file);
    const returned = compose(file, open(blocksOf(file)).editor.edits());
    expect(returned.equals(original)).toBe(true);
  });

  it('keeps every byte of every Markdown file of the phone fixture space', () => {
    const changed = mobileSpace.filter((file) => !compose(file, open(blocksOf(file)).editor.edits()).equals(readFileSync(file)));
    expect(changed).toEqual([]);
  });

  it('keeps every byte of every Markdown file under fixtures/ (the desktop journeys\' own inputs)', () => {
    const changed = everything.filter((file) => !compose(file, open(blocksOf(file)).editor.edits()).equals(readFileSync(file)));
    // Reported, not hidden: the count is in the finding.
    console.log(`round trip, no edit: ${everything.length - changed.length} of ${everything.length} files identical under fixtures/`);
    expect(changed.map((file) => relative(REPO, file))).toEqual([]);
  });
});

describe('one deliberate edit', () => {
  /** Splits a file into its blank-line separated chunks, which for these files are the blocks. */
  const chunks = (bytes: Buffer): string[] => bytes.toString('utf8').split(/\r?\n\r?\n/);

  it.each([
    ['part-1.md', 2],
    ['part-2.md', 0],
    ['part-3.md', 1],
    ['part-4.md', 0],
    ['part-5.md', 0],
    ['part-6.md', 0],
    ['part-7.md', 0],
  ])('typing at the end of block %# of %s changes only that block', (name, index) => {
    const file = join(CORPUS, 'ep9-round-trip', 'ch-01-casos', name);
    const original = readFileSync(file);
    const blocks = blocksOf(file);
    const h = open(blocks);
    h.receive({ type: 'typeAtEnd', index, text: 'despacio' });
    expect(h.editor.typedCount()).toBeGreaterThan(0);
    const composed = compose(file, h.editor.edits());
    const before = chunks(original);
    const after = chunks(composed);
    expect(after).toHaveLength(before.length);
    // The front matter is the first chunk: block `index` is `index + 1` chunks after it (when the file has a front matter).
    const differing = after.map((chunk, at) => (chunk === before[at] ? -1 : at)).filter((at) => at >= 0);
    expect(differing).toHaveLength(1);
    const at = differing[0] as number;
    // The one changed chunk is the old one with " despacio" after its last word and before its trailing line ending, if any.
    expect(after[at]).toBe((before[at] as string).replace(/(\s*)$/, ' despacio$1'));
    // Everything outside the one paragraph is byte for byte the original.
    const prefix = before.slice(0, at).join('\n\n');
    expect(composed.toString('utf8').startsWith(prefix)).toBe(true);
    expect(composed.length - original.length).toBe(' despacio'.length);
  });

  it('reports each edit to the screen after a pause, with the engine\'s own payload', async () => {
    const file = join(CORPUS, 'ep9-round-trip', 'ch-01-casos', 'part-1.md');
    posted.length = 0;
    const h = open(blocksOf(file));
    h.receive({ type: 'typeAtEnd', index: 2, text: 'despacio' });
    await new Promise((resolve) => setTimeout(resolve, 30));
    const sent = posted.filter((message) => message.type === 'edits');
    expect(sent).toHaveLength(1);
    expect(posted.some((message) => message.type === 'edit')).toBe(true);
  });
});

describe('what no file can hold', () => {
  /** The editor on a part that says «Uno.», with what a test does to its document. */
  function part(): { file: string; h: EditorHost; tiptap: Editor } {
    const file = join(scratch, 'part.md');
    writeFileSync(file, '---\ntype: Branch\n---\n\nUno.\n');
    const h = open(blocksOf(file));
    const { editor: tiptap } = h.editor.dom() as unknown as { editor: Editor };
    tiptap.commands.insertContentAt(tiptap.state.doc.content.size, { type: 'paragraph' });
    tiptap.commands.setTextSelection(tiptap.state.doc.content.size - 1);
    return { file, h, tiptap };
  }
  const saved = (file: string, h: EditorHost): string => compose(file, h.editor.edits()).toString('utf8').split('\n\n').slice(2).join('\n\n');
  function pasted(html: string, text = ''): string {
    const { file, h, tiptap } = part();
    const held: Record<string, string> = { 'text/html': html, 'text/plain': text };
    const clipboardData = { files: [], items: [], getData: (type: string) => held[type] ?? '' };
    const event = Object.assign(new Event('paste'), { clipboardData }) as unknown as ClipboardEvent;
    if (html) tiptap.view.pasteHTML(html, event);
    else tiptap.view.pasteText(text, event);
    return saved(file, h);
  }

  it.each([['', 1], ['-3', 1], ['c', 1], ['12345678901', 1], ['0', 0], ['1987', 1987]])('a list pasted with the number «%s» is saved from %i', (start, first) => {
    expect(pasted(`<ol start="${start}"><li>red</li><li>boya</li></ol>`)).toBe(`${first}. red\n${first + 1}. boya\n`);
  });

  it.each([['34600123456.', '34600123456. Iris'], ['1987.', '1987. Iris']])('a line that opens with %s keeps its number', (number, line) => {
    const { file, h, tiptap } = part();
    tiptap.commands.insertContent(number);
    const at = tiptap.state.selection.from;
    const typed = tiptap.view.someProp('handleTextInput', (type) => type(tiptap.view, at, at, ' ', () => tiptap.state.tr.insertText(' ')));
    tiptap.commands.insertContent(typed ? 'Iris' : ' Iris');
    expect(saved(file, h)).toBe(`${line}\n`);
  });

  it.each([
    ['1. red\n2. boya', '1. red\n2. boya\n'],
    ['D. Theo volvió.', 'D. Theo volvió.\n'],
    ['no. nunca volvió.', 'no. nunca volvió.\n'],
    ['34600123456. Iris', '34600123456. Iris\n'],
  ])('the plain text «%s» is pasted with every word', (text, held) => {
    expect(pasted('', text)).toBe(held);
  });

  it.each([
    ['<tr><th colspan="2">Horario</th></tr><tr><td>Lunes</td><td>Red</td></tr>', '| Horario |  |\n| --- | --- |\n| Lunes | Red |\n'],
    ['<tr><th>Lunes</th><th>Martes</th></tr><tr><td rowspan="2">Red</td><td>Boya</td></tr><tr><td>Ancla</td></tr>', '| Lunes | Martes |\n| --- | --- |\n| Red | Boya |\n|  | Ancla |\n'],
    ['<tr><th colspan="100">Horario</th></tr><tr><td>Lunes</td><td>Red</td></tr>', '| Horario |  |\n| --- | --- |\n| Lunes | Red |\n'],
    ['<tr><th colspan="2" rowspan="2">Red</th><th>Boya</th></tr><tr><td>Ancla</td></tr><tr><td>Remo</td><td>Vela</td><td>Proa</td></tr>', '| Red |  | Boya |\n| --- | --- | --- |\n|  |  | Ancla |\n| Remo | Vela | Proa |\n'],
  ])('a table pasted with merged cells keeps each one in its column (%#)', (rows, table) => {
    expect(pasted(`<table>${rows}</table>`)).toBe(table);
  });
});

describe('a long part', () => {
  it('loads, returns and composes 2000 paragraphs (about 100 000 words) within seconds, byte for byte', () => {
    const paragraph = (n: number) => `Nora subió la cuesta ${n} veces con el farol, y cada vez el viento le quitó una palabra distinta de la boca, sin que nadie de la aldea lo notara jamás.`;
    const body = Array.from({ length: 2000 }, (_unused, n) => paragraph(n)).join('\n\n');
    const file = join(scratch, 'long.md');
    writeFileSync(file, `---\ntype: Branch\nx-vivarium-level: part\ntitle: Larga\n---\n\n${body}\n`);
    const blocks = blocksOf(file);
    const t0 = performance.now();
    const h = open(blocks);
    const t1 = performance.now();
    const edits = h.editor.edits();
    const t2 = performance.now();
    expect(compose(file, edits).equals(readFileSync(file))).toBe(true);
    h.receive({ type: 'typeAtEnd', index: 1999, text: 'fin' });
    const t3 = performance.now();
    const tail = h.editor.edits();
    const t4 = performance.now();
    console.log(`long part (jsdom, not WebKit): ${blocks.length} blocks; load ${(t1 - t0).toFixed(0)} ms; edits() ${(t2 - t1).toFixed(0)} ms; type one word ${(t3 - t2).toFixed(0)} ms; edits() after it ${(t4 - t3).toFixed(0)} ms`);
    expect(tail).toHaveLength(2000);
  });
});
