// What each block of the menu does to the line the caret is on, after the slash and what follows it are gone.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/writing/blocks';
import { drawnTemplate } from '../rules/documents/drawn';
import { newBlockId } from '../rules/ids';
import type { InsertId } from '../rules/writing/insert';
import { DETAILS, DETAILS_CONTENT, DETAILS_SUMMARY, DRAWN, VERSE } from '../rules/writing/rich';
import { askDate, askLink } from './asks';
import { pickFile, pickMedia } from './media-files';
import { waitForPicture } from './media-waiting';

/** What the screen that holds the text does for the blocks that reach past the editor. */
export interface InsertHooks {
  scene: () => void;
  comment: () => void;
  draft: () => void;
  ask: () => void;
  dictate: () => void;
  /** Opens a new root, with the name the author typed when there is one. */
  createRoot: (name: string | null) => void;
  /** Opens where an AI is connected. */
  connect: () => void;
  /** Told of each block inserted, to offer it first the next time. */
  used: (id: InsertId) => void;
}

/** The kind a notice is saved as: the one GitHub draws as information. */
export const NOTICE = 'NOTE';

const turn = (editor: Editor) => editor.chain().focus().clearNodes();
const heading = (level: 1 | 2 | 3 | 4) => (editor: Editor) => void turn(editor).setHeading({ level }).run();

type Run = (editor: Editor, hooks: InsertHooks) => void;

const RUN: Partial<Record<InsertId, Run>> = {
  scene: (_editor, hooks) => hooks.scene(),
  mention: (editor) => void editor.chain().focus().insertContent('@').run(),
  root: (_editor, hooks) => hooks.createRoot(null),
  part: (editor) => void editor.chain().focus().insertContent('[[').run(),
  comment: (editor, hooks) => commentLine(editor, hooks),
  text: (editor) => void turn(editor).run(),
  h1: heading(1),
  h2: heading(2),
  h3: heading(3),
  h4: heading(4),
  bullet: (editor) => void turn(editor).toggleBulletList().run(),
  ordered: (editor) => void turn(editor).toggleOrderedList().run(),
  task: (editor) => void turn(editor).toggleTaskList().run(),
  details: (editor) => insertDetails(editor),
  quote: (editor) => void turn(editor).toggleBlockquote().run(),
  verse: (editor) => void turn(editor).setNode(VERSE).run(),
  notice: (editor) => void turn(editor).wrapIn('blockquote', { notice: NOTICE }).run(),
  table: (editor) => void editor.chain().focus().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run(),
  rule: (editor) => insertRule(editor),
  image: (editor) => waitForPicture(editor),
  gallery: (editor) => pickMedia(editor, 'image'),
  video: (editor) => pickMedia(editor, 'video'),
  audio: (editor) => pickMedia(editor, 'audio'),
  code: (editor) => void turn(editor).setCodeBlock().run(),
  file: (editor) => pickFile(editor),
  link: (editor) => askLink(editor),
  date: (editor) => askDate(editor),
  draft: (_editor, hooks) => hooks.draft(),
  ask: (_editor, hooks) => hooks.ask(),
  dictate: (_editor, hooks) => hooks.dictate(),
};

/** Puts the block `id` where the caret is. */
export function runInsert(editor: Editor, id: InsertId, hooks: InsertHooks): void {
  const drawn = drawnTemplate(id);
  if (drawn) insertDrawn(editor, drawn);
  else RUN[id]?.(editor, hooks);
  hooks.used(id);
}

/** Puts `blocks` in the place of the empty line the caret is on, or after the block that holds words, with a line below to go on in. */
export function insertBlock(editor: Editor, block: ProseNode, caret: 'inside' | 'after'): void {
  const { state, view } = editor;
  const { $from } = state.selection;
  const next = state.schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() });
  const line = $from.depth ? $from.node(1) : null;
  const empty = line?.type.name === PARAGRAPH && line.content.size === 0;
  const from = !line ? $from.pos : empty ? $from.before(1) : $from.after(1);
  const to = line ? $from.after(1) : from;
  const last = to >= state.doc.content.size;
  const tr = state.tr.replaceWith(from, to, last || caret === 'after' ? [block, next] : [block]);
  const at = caret === 'after' ? from + block.nodeSize + 1 : from + 1;
  view.dispatch(tr.setSelection(TextSelection.near(tr.doc.resolve(at))).scrollIntoView());
  view.focus();
}

/** A drawn block takes the keys itself once it is in the text. */
export function insertDrawn(editor: Editor, { info, text }: { info: string; text: string }): void {
  const id = newBlockId();
  insertBlock(editor, editor.schema.nodes[DRAWN]!.create({ [BLOCK_ID]: id, info, text }), 'after');
  let at = -1;
  editor.state.doc.forEach((node, pos) => {
    if (node.attrs[BLOCK_ID] === id) at = pos;
  });
  const dom = at < 0 ? null : editor.view.nodeDOM(at);
  if (dom instanceof HTMLElement) focusFirst(dom);
}

/** How many frames a field may take to be drawn before the keys are left where they are. */
const FRAMES = 30;

/** Puts the keys in the first field of a block, as soon as the field can take them. */
export function focusFirst(block: HTMLElement, frames = FRAMES): void {
  const field = block.querySelector<HTMLElement>('[data-first-field]');
  field?.focus();
  if (frames > 0 && block.isConnected && (!field || document.activeElement !== field)) requestAnimationFrame(() => focusFirst(block, frames - 1));
}

/** A folding block whose line in sight is what the line said, open and with the caret in it. */
function insertDetails(editor: Editor): void {
  turn(editor).run();
  const { state, view } = editor;
  const { $from } = state.selection;
  const { nodes } = state.schema;
  const words = $from.parent.textContent;
  const summary = nodes[DETAILS_SUMMARY]!.create(null, words ? state.schema.text(words) : null);
  const content = nodes[DETAILS_CONTENT]!.create(null, nodes[PARAGRAPH]!.create());
  const block = nodes[DETAILS]!.create({ [BLOCK_ID]: newBlockId() }, [summary, content]);
  const start = $from.before(1);
  const tr = state.tr.replaceWith(start, $from.after(1), block);
  view.dispatch(tr.setSelection(TextSelection.create(tr.doc, start + 2 + words.length)).scrollIntoView());
  view.focus();
}

/** Comments on what is selected or, with only a caret, on its line. */
export function commentLine(editor: Editor, hooks: Pick<InsertHooks, 'comment'>): void {
  if (editor.state.selection.empty) selectLine(editor);
  hooks.comment();
}

/** The words a comment is about: the line the caret is on, or the line before it when that one is empty. */
function selectLine(editor: Editor): void {
  const { state } = editor;
  const $from = state.selection.$from;
  let block = $from.parent;
  let start = $from.start();
  if (!block.textContent.trim() && $from.depth > 0) {
    const before = state.doc.resolve($from.before()).nodeBefore;
    if (before?.isTextblock) {
      block = before;
      start = $from.before() - before.nodeSize + 1;
    }
  }
  if (block.textContent.trim()) editor.commands.setTextSelection({ from: start, to: start + block.content.size });
}

/** A separator goes after the block, with a paragraph below it to carry on writing in. */
function insertRule(editor: Editor): void {
  const rule = editor.schema.nodes[FIXED]!.create({ [BLOCK_ID]: newBlockId(), text: '---', rule: true });
  insertBlock(editor, rule, 'after');
}
