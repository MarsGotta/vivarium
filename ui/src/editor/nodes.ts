// The editor's own pieces: paragraphs that carry the engine's block id, blocks the editor cannot model
// (shown read-only, their bytes kept by the engine), and the plugin that keeps every id unique.
import { Extension, Node } from '@tiptap/core';
import Paragraph from '@tiptap/extension-paragraph';
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { EditorState, Transaction } from '@tiptap/pm/state';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import type { Decoration, NodeView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { BLOCK_ID, FIXED, isEditableComment, lockedBecause } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { isSceneBreak, isSceneMarker, STARS } from '../rules/writing/scenes';
import type { FixedCommentMark } from './comment-marks';
import type { FixedMarks } from './norm-marks';
import type { FixedListenMark } from './listen-marks';
import { breakClass, breakElement } from './scene-breaks';

/** A paragraph that remembers which block of the file it came from. */
export const IdentifiedParagraph = Paragraph.extend({
  addAttributes() {
    return { [BLOCK_ID]: { default: null, rendered: false } };
  },
});

/** A block the editor cannot model: a scene break, a heading, a list, a footnote… Read-only, never rewritten. */
export const FixedBlock = Node.create<{ open: ((blockId: string, anchor: HTMLElement) => void) | null }>({
  name: FIXED,
  group: 'block',
  atom: true,
  selectable: false,
  draggable: false,
  addOptions() {
    return { open: null };
  },
  addAttributes() {
    return {
      [BLOCK_ID]: { default: null, rendered: false },
      text: { default: '', rendered: false },
      rule: { default: false, rendered: false },
    };
  },
  parseHTML() {
    return [];
  },
  renderHTML({ node }) {
    if (node.attrs['rule'] === true) {
      const text = String(node.attrs['text']);
      return isSceneBreak(text) ? ['p', { style: 'text-align: center' }, STARS] : ['hr', { class: breakClass(text) }];
    }
    return ['div', { class: 'vv-fixed' }, String(node.attrs['text'])];
  },
  /** What a selection copied from the page says of it as plain text. */
  renderText({ node }) {
    if (node.attrs['rule'] !== true) return '';
    return isSceneBreak(String(node.attrs['text'])) ? STARS : '---';
  },
  addNodeView() {
    const open = this.options.open;
    return ({ node, decorations, getPos, editor }) => new FixedBlockView(node, decorations, {
      open,
      number: () => sceneNumber(editor.state.doc, getPos()),
      comment: {
        editable: () => editor.isEditable,
        commit: (text) => {
          const position = getPos();
          if (position !== undefined) editor.view.dispatch(editor.state.tr.setNodeAttribute(position, 'text', text));
        },
        leave: () => editor.view.focus(),
      },
    });
  },
});

/** Whether a read-only block is a row that changes scene; a row of dashes only divides the text. */
function changesScene(node: ProseNode): boolean {
  return node.attrs['rule'] === true && isSceneBreak(String(node.attrs['text']));
}

/** How many scene breaks come before a block, plus one: the number of the scene the block sits in. */
function sceneNumber(doc: ProseNode, position: number | undefined): number {
  let count = 1;
  doc.forEach((child, offset) => {
    if (position !== undefined && offset < position && child.type.name === FIXED && changesScene(child)) count += 1;
  });
  return count;
}

/** What a read-only block needs to be a scene's divider: how to open its data, and which scene it is. */
interface SceneHooks {
  open: ((blockId: string, anchor: HTMLElement) => void) | null;
  number: () => number;
  comment: CommentHooks;
}

/** What a comment of the file, edited as raw text in its block, asks of the editor. */
interface CommentHooks {
  /** Whether the text can be changed now: it cannot while it is protected. */
  editable: () => boolean;
  /** Saves the text as the author typed it, as an edit of the block. */
  commit: (text: string) => void;
  /** Gives the focus back to the text. */
  leave: () => void;
}

/**
 * Draws a read-only block, underlining only the stretches a norm slip marks, never the whole block. A scene
 * break is drawn as its rule with a quiet tab that opens the scene's data; the marker of the first scene,
 * which is a comment in the file, is drawn as that tab alone.
 */
class FixedBlockView implements NodeView {
  readonly dom: HTMLElement;
  private node: ProseNode;
  private readonly hooks: SceneHooks;
  private readonly tab: HTMLButtonElement | null;
  /** The plain text field of a comment of the file while the author edits it; its text is the block's. */
  private field: HTMLTextAreaElement | null = null;
  /** What the block held when the field opened or when it was last valid: the text it goes back to when what is typed is not a comment. */
  private kept = '';
  /** The marks the block wore when it was last drawn, drawn again when the field closes. */
  private marked: readonly Decoration[] = [];

  constructor(node: ProseNode, decorations: readonly Decoration[], hooks: SceneHooks) {
    this.node = node;
    this.hooks = hooks;
    const scene = isScene(node);
    this.dom = document.createElement(scene ? 'div' : node.attrs['rule'] === true ? 'hr' : 'div');
    this.tab = scene ? this.makeTab() : null;
    this.render(node, decorations);
    this.dom.addEventListener('mousedown', this.onPress);
    this.dom.addEventListener('keydown', this.onKey);
  }

  update(node: ProseNode, decorations: readonly Decoration[]): boolean {
    if (node.type !== this.node.type || isScene(node) !== isScene(this.node) || (node.attrs['rule'] === true) !== (this.node.attrs['rule'] === true)) return false;
    this.node = node;
    // The field holds what the author is typing: the block is drawn again once she leaves it.
    if (this.field) return true;
    this.render(node, decorations);
    return true;
  }

  /** Whether the block is a comment of the file that the author may edit here, as raw text. */
  private editable(): boolean {
    return !this.tab && this.node.attrs['rule'] !== true && isEditableComment(String(this.node.attrs['text'] ?? '')) && this.hooks.comment.editable();
  }

  private readonly onPress = (event: MouseEvent): void => {
    if (this.field || event.button !== 0 || !this.editable()) return;
    event.preventDefault();
    this.edit();
  };

  private readonly onKey = (event: KeyboardEvent): void => {
    if (this.field || event.target !== this.dom || event.key !== 'Enter' || !this.editable()) return;
    event.preventDefault();
    this.edit();
  };

  /** Opens the plain text field: no formatting, the bytes of the comment as they are. */
  private edit(): void {
    const original = String(this.node.attrs['text'] ?? '');
    const crlf = original.includes('\r\n');
    const field = document.createElement('textarea');
    field.className = 'vv-fixed-field';
    field.value = original.replace(/\r\n/g, '\n');
    field.rows = Math.max(1, field.value.split('\n').length);
    field.spellcheck = false;
    field.setAttribute('aria-label', es.formatting.commentField.label);
    this.kept = original;
    const warning = document.createElement('p');
    warning.className = 'vv-fixed-invalid';
    warning.textContent = es.formatting.commentField.invalid;
    warning.hidden = true;
    field.addEventListener('input', () => {
      const typed = crlf ? field.value.replace(/\n/g, '\r\n') : field.value;
      field.rows = Math.max(1, field.value.split('\n').length);
      const valid = isEditableComment(typed);
      warning.hidden = valid;
      field.setAttribute('aria-invalid', String(!valid));
      if (valid && typed !== this.kept) {
        this.kept = typed;
        this.hooks.comment.commit(typed);
      }
    });
    field.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      field.blur();
      this.hooks.comment.leave();
    });
    // What is not a comment is never saved: leaving the field puts back the last text that was one.
    field.addEventListener('blur', () => this.close(field));
    this.field = field;
    this.dom.textContent = '';
    this.dom.append(field, warning);
    this.dom.removeAttribute('tabindex');
    field.focus();
  }

  private close(field: HTMLTextAreaElement): void {
    if (this.field !== field) return;
    this.field = null;
    this.render(this.node, this.marked);
  }

  private makeTab(): HTMLButtonElement {
    const tab = document.createElement('button');
    tab.type = 'button';
    tab.className = 'vv-scene-tab';
    tab.addEventListener('click', () => this.hooks.open?.(String(this.node.attrs[BLOCK_ID]), tab));
    return tab;
  }

  private render(node: ProseNode, decorations: readonly Decoration[]): void {
    if (this.tab) {
      this.renderScene(node, this.tab);
      return;
    }
    if (node.attrs['rule'] === true) {
      this.dom.className = breakClass(String(node.attrs['text']));
      return;
    }
    this.dom.className = 'vv-fixed';
    this.marked = decorations;
    const text = String(node.attrs['text'] ?? '');
    const editable = this.editable();
    this.dom.title = editable ? es.formatting.commentField.title : es.formatting.locked[lockedBecause(text)];
    this.dom.toggleAttribute('data-editable', editable);
    if (editable) this.dom.tabIndex = 0;
    else this.dom.removeAttribute('tabindex');
    this.dom.textContent = '';
    const marks = markedRanges(decorations);
    const edges = [...new Set([0, text.length, ...marks.flatMap(({ from, to }) => [from, to])])].sort((a, b) => a - b);
    for (let index = 1; index < edges.length; index += 1) {
      const from = edges[index - 1];
      const to = edges[index];
      const covering = marks.filter((mark) => from >= mark.from && to <= mark.to);
      if (covering.length) {
        const span = document.createElement('span');
        span.className = covering.map((mark) => mark.className).join(' ');
        const commentId = covering.find((mark) => mark.commentId)?.commentId;
        if (commentId) span.dataset['commentId'] = commentId;
        span.textContent = text.slice(from, to);
        this.dom.append(span);
      } else {
        this.dom.append(text.slice(from, to));
      }
    }
  }

  private renderScene(node: ProseNode, tab: HTMLButtonElement): void {
    const rule = node.attrs['rule'] === true;
    const number = rule ? this.hooks.number() + 1 : 1;
    const label = es.scenes.scene.replace('{n}', String(number));
    this.dom.className = rule ? 'vv-scene vv-scene-break' : 'vv-scene vv-scene-head';
    this.dom.dataset['scene'] = String(number - 1);
    tab.textContent = label;
    tab.setAttribute('aria-label', es.scenes.tab.replace('{n}', String(number)));
    this.dom.textContent = '';
    if (rule) this.dom.append(breakElement(String(node.attrs['text'])));
    this.dom.append(tab);
  }

  /** The tab takes its own clicks; the editor never sees them. */
  stopEvent(event: Event): boolean {
    if (event.target instanceof HTMLElement && event.target.closest('.vv-scene-tab') !== null) return true;
    // The field of a comment takes its own events; so does the block that opens it.
    if (this.field && event.target instanceof globalThis.Node && this.dom.contains(event.target)) return true;
    return this.editable() && (event.type === 'mousedown' || (event.type === 'keydown' && event.target === this.dom));
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/** Whether a read-only block is a scene's divider: a row that changes scene, or the marker of the first scene. */
function isScene(node: ProseNode): boolean {
  return changesScene(node) || isSceneMarker(String(node.attrs['text'] ?? ''));
}

/** Inline ranges carried by the read-only block's node decorations. */
function markedRanges(decorations: readonly Decoration[]): (FixedListenMark & { commentId?: string })[] {
  return decorations.flatMap((deco) => {
    const { marks, current, listen, comment } = deco.spec as Partial<FixedMarks & { listen: FixedListenMark[]; comment: FixedCommentMark }>;
    return [
      ...(marks ?? []).map(([from, to]) => ({ from, to, className: current?.[0] === from && current[1] === to ? 'vv-norm vv-leaf vv-leaf-on vv-norm-current' : 'vv-norm vv-leaf' })),
      ...(listen ?? []),
      ...(comment ? [comment] : []),
    ];
  });
}

const IDS_KEY = new PluginKey('vivarium-block-ids');
const FIXED_KEY = new PluginKey('vivarium-fixed-blocks');

/** Marks the transaction that puts the engine's blocks in place after it changed the part itself (a scene started or joined). */
export const ENGINE_BLOCKS = 'vivarium-engine-blocks';

/** Marks the transaction of a read-only block the author copied or took away from its menu: the only way one comes or goes. */
export const EXPLICIT_FIXED = 'vivarium-explicit-fixed';

/** The fixed blocks of a document, in order: their ids, and whether each is a thematic break. */
function fixedBlocks(doc: ProseNode): { id: string; rule: boolean }[] {
  const blocks: { id: string; rule: boolean }[] = [];
  doc.forEach((node) => {
    if (node.type.name === FIXED) blocks.push({ id: String(node.attrs[BLOCK_ID]), rule: node.attrs['rule'] === true });
  });
  return blocks;
}

/**
 * Of two blocks with one name the first keeps it, unless only the other was there before: undo brings a block back with the name it
 * had, and the engine may have given that one to another since.
 */
function withUniqueIds(before: EditorState, state: EditorState): Transaction | null {
  const named = new Map<unknown, { node: ProseNode; offset: number }>();
  const unnamed: number[] = [];
  const wasThere = (node: ProseNode): boolean => before.doc.children.includes(node);
  state.doc.forEach((node, offset) => {
    const id: unknown = node.attrs[BLOCK_ID];
    const other = named.get(id);
    if (!id || (other && (wasThere(other.node) || !wasThere(node)))) return void unnamed.push(offset);
    if (other) unnamed.push(other.offset);
    named.set(id, { node, offset });
  });
  if (unnamed.length === 0) return null;
  const fix = state.tr;
  for (const offset of unnamed) fix.setNodeAttribute(offset, BLOCK_ID, newBlockId());
  // The id is bookkeeping: it is not an edit, it stays out of the undo history and moves no selection.
  return fix.setMeta('addToHistory', false);
}

/** Gives every block an id that is unique in the document: a paragraph split with Enter gets a fresh one. */
export const UniqueBlockIds = Extension.create({
  name: 'uniqueBlockIds',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: IDS_KEY,
        appendTransaction: (transactions, before, state) => (transactions.some((tr) => tr.docChanged) ? withUniqueIds(before, state) : null),
      }),
    ];
  },
});

/**
 * A block the editor cannot model is read-only: typing inside it is already impossible, and this keeps
 * a selection that runs over it (dragged across, replaced by a keystroke, cut, or cleared with select
 * all) from taking it away. A change that would remove one is not made at all, and the only one the
 * editor may add is a thematic break (a separator, a scene break). Taking a scene break away is the
 * engine's join of two scenes, never an edit of the text.
 */
export const KeepFixedBlocks = Extension.create({
  name: 'keepFixedBlocks',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: FIXED_KEY,
        filterTransaction: (transaction, state) => {
          // Undo and redo replay what the author did, a read-only block taken away or copied from its menu included.
          if (!transaction.docChanged || transaction.getMeta(ENGINE_BLOCKS) === true || transaction.getMeta(EXPLICIT_FIXED) === true || transaction.getMeta('history$') !== undefined) return true;
          const before = fixedBlocks(state.doc);
          const after = fixedBlocks(transaction.doc);
          const kept = after.filter((block) => before.some((old) => old.id === block.id));
          const added = after.filter((block) => !before.some((old) => old.id === block.id));
          // Every block stays, and the author's own move (a drag, a menu entry, a key) may put them in another order.
          return kept.length === before.length && added.every((block) => block.rule);
        },
      }),
    ];
  },
});
