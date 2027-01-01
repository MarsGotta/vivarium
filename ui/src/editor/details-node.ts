// A folding block: a line that stays in sight and what it folds away. The file keeps it as HTML inside Markdown, which other
// tools fold too. Whether it is open is only how it is being looked at: it is never written.
import { Node } from '@tiptap/core';
import { closeHistory } from '@tiptap/pm/history';
import type { Node as ProseNode, ResolvedPos } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, TextSelection, type Transaction } from '@tiptap/pm/state';
import { type Decoration, DecorationSet, Decoration as Draw, type NodeView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { DETAILS, DETAILS_CONTENT, DETAILS_SUMMARY } from '../rules/writing/rich';

const copy = es.insert;
const CARET = new PluginKey('vivarium-fold-caret');

/** The folding block a position is in, with where it starts and the depth it has there. */
function foldAt($pos: ResolvedPos): { node: ProseNode; pos: number; depth: number } | null {
  for (let depth = $pos.depth; depth > 0; depth -= 1) {
    if ($pos.node(depth).type.name === DETAILS) return { node: $pos.node(depth), pos: $pos.before(depth), depth };
  }
  return null;
}

/** Marks the block whose folded text holds the caret, so that it opens: a jump to a word never lands out of sight. */
function caretInside(state: EditorState): DecorationSet {
  const found = foldAt(state.selection.$from);
  if (!found || state.selection.$from.node(found.depth + 1).type.name !== DETAILS_CONTENT) return DecorationSet.empty;
  return DecorationSet.create(state.doc, [Draw.node(found.pos, found.pos + found.node.nodeSize, {}, { caret: true })]);
}

/** Enter on the line that stays in sight goes to the text under it. */
function enterFold(state: EditorState): Transaction | null {
  const { $from, empty } = state.selection;
  if (!empty || $from.parent.type.name !== DETAILS_SUMMARY) return null;
  const content = $from.after() + 1;
  return state.tr.setSelection(TextSelection.near(state.doc.resolve(content))).scrollIntoView();
}

/** Enter on an empty last line of the folded text goes on after the block, as it does in a list. */
function leaveFold(state: EditorState): Transaction | null {
  const { $from, empty } = state.selection;
  const found = foldAt($from);
  if (!found || !empty || $from.depth !== found.depth + 2 || $from.parent.type.name !== PARAGRAPH || $from.parent.content.size > 0) return null;
  const content = $from.node(found.depth + 1);
  if (content.childCount < 2 || $from.index(found.depth + 1) !== content.childCount - 1) return null;
  const next = state.schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() });
  const tr = state.tr.delete($from.before(), $from.after());
  const after = found.pos + found.node.nodeSize - $from.parent.nodeSize;
  return tr.insert(after, next).setSelection(TextSelection.create(tr.doc, after + 1)).scrollIntoView();
}

/** The blocks a folding block holds, the line in sight first, as paragraphs of the text. */
export function unfolded(node: ProseNode): ProseNode[] {
  const paragraph = node.type.schema.nodes[PARAGRAPH]!;
  const blocks: ProseNode[] = [paragraph.create(null, node.child(0).content)];
  node.child(1).forEach((child) => blocks.push(child));
  return blocks.filter((block, at) => at === 0 || block.type !== paragraph || block.content.size > 0);
}

/** Backspace at the start of the line in sight takes the fold away and leaves its text. */
function unfold(state: EditorState): Transaction | null {
  const { $from, empty } = state.selection;
  const found = foldAt($from);
  if (!found || !empty || $from.parentOffset > 0 || $from.parent.type.name !== DETAILS_SUMMARY) return null;
  const tr = closeHistory(state.tr).replaceWith(found.pos, found.pos + found.node.nodeSize, unfolded(found.node));
  return tr.setSelection(TextSelection.create(tr.doc, found.pos + 1));
}

class FoldView implements NodeView {
  readonly dom = document.createElement('div');
  readonly contentDOM = document.createElement('div');
  private readonly toggle = document.createElement('button');
  private readonly icon = document.createElement('ki-icon');

  constructor(
    private node: ProseNode,
    decorations: readonly Decoration[],
    private readonly closed: () => void,
  ) {
    this.dom.className = 'vv-fold';
    this.toggle.type = 'button';
    this.toggle.className = 'vv-fold-toggle';
    this.toggle.contentEditable = 'false';
    this.icon.setAttribute('size', 'sm');
    this.toggle.append(this.icon);
    this.toggle.addEventListener('mousedown', (event) => event.preventDefault());
    this.toggle.addEventListener('click', () => this.show(this.dom.dataset['open'] === undefined, true));
    this.contentDOM.className = 'vv-fold-in';
    this.dom.append(this.toggle, this.contentDOM);
    // One that has just been made is open, to be filled in.
    this.show(node.child(1).textContent === '' || holdsCaret(decorations), false);
  }

  private show(open: boolean, byHand: boolean): void {
    if (open) this.dom.dataset['open'] = '';
    else delete this.dom.dataset['open'];
    this.icon.setAttribute('name', open ? 'chevron-down' : 'chevron-right');
    this.toggle.setAttribute('aria-expanded', String(open));
    this.toggle.setAttribute('aria-label', open ? copy.closeFold : copy.openFold);
    if (!open && byHand) this.closed();
  }

  update(node: ProseNode, decorations: readonly Decoration[]): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    if (holdsCaret(decorations)) this.show(true, false);
    return true;
  }

  stopEvent(event: Event): boolean {
    return event.target instanceof globalThis.Node && this.toggle.contains(event.target);
  }

  ignoreMutation(mutation: { target: globalThis.Node }): boolean {
    return !this.contentDOM.contains(mutation.target);
  }
}

function holdsCaret(decorations: readonly Decoration[]): boolean {
  return decorations.some(({ spec }) => (spec as { caret?: boolean }).caret === true);
}

export const DetailsSummary = Node.create({
  name: DETAILS_SUMMARY,
  content: 'text*',
  // The file keeps this line as words alone.
  marks: '',
  defining: true,
  selectable: false,
  parseHTML: () => [{ tag: 'div.vv-fold-line' }],
  renderHTML: () => ['div', { class: 'vv-fold-line', 'data-placeholder': copy.foldTitle }, 0],
});

export const DetailsContent = Node.create({
  name: DETAILS_CONTENT,
  content: '(paragraph | heading | bulletList | orderedList | taskList | blockquote | table | codeBlock)+',
  defining: true,
  selectable: false,
  parseHTML: () => [{ tag: 'div.vv-fold-body' }],
  renderHTML: () => ['div', { class: 'vv-fold-body' }, 0],
});

export const Details = Node.create({
  name: DETAILS,
  group: 'block',
  content: `${DETAILS_SUMMARY} ${DETAILS_CONTENT}`,
  defining: true,
  isolating: true,
  addAttributes() {
    return { [BLOCK_ID]: { default: null, rendered: false } };
  },
  parseHTML: () => [{ tag: 'div.vv-fold' }],
  renderHTML: () => ['div', { class: 'vv-fold' }, 0],
  addNodeView() {
    return ({ node, decorations, getPos, editor }) =>
      new FoldView(node, decorations, () => {
        const pos = getPos();
        const { state, view } = editor;
        const found = foldAt(state.selection.$from);
        if (pos === undefined || found?.pos !== pos || state.selection.$from.parent.type.name === DETAILS_SUMMARY) return;
        // The caret does not stay where nothing shows it.
        view.dispatch(state.tr.setSelection(TextSelection.create(state.doc, pos + 2 + found.node.child(0).content.size)));
      });
  },
  addKeyboardShortcuts() {
    const run = (step: (state: EditorState) => Transaction | null) => {
      const tr = step(this.editor.state);
      if (tr) this.editor.view.dispatch(tr);
      return tr !== null;
    };
    return {
      Enter: () => run(enterFold) || run(leaveFold),
      Backspace: () => run(unfold),
    };
  },
  addProseMirrorPlugins() {
    return [new Plugin({ key: CARET, props: { decorations: caretInside } })];
  },
});
