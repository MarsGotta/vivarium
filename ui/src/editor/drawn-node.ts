// A fence that Vivarium draws: a view of the roots, a chart, a diagram or a form. The file keeps it as a fence of plain words
// anyone can read; the node holds those words, and what draws them for the author never changes them unless the author does.
import { type Editor, Node } from '@tiptap/core';
import { closeHistory } from '@tiptap/pm/history';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { NodeSelection } from '@tiptap/pm/state';
import type { NodeView } from '@tiptap/pm/view';
import { BLOCK_ID } from '../rules/writing/blocks';
import { DRAWN, type DrawnKind, drawnKind } from '../rules/writing/rich';

/** What a drawing asks of the editor. */
export interface DrawnHost {
  /**
   * Writes the words of the fence, as an edit of the author's. Writes that share a `run` (when the author went into one field) are
   * undone together: undo takes back one field at a time.
   */
  write: (text: string, run?: number) => void;
  /** Whether the text can be changed now. */
  editable: () => boolean;
  /** Gives the keys back to the text, after the block. */
  leave: () => void;
}

/** One block on the screen: its element, and how it is drawn again when its words change. */
export interface Drawing {
  readonly element: HTMLElement;
  update: (text: string) => void;
  /** Told when the text stops, or starts again, taking changes: a locked drawing has nothing to press. */
  lock?: (locked: boolean) => void;
  destroy?: () => void;
}

export type Drawer = (text: string, host: DrawnHost) => Drawing;

export interface DrawnBlockOptions {
  /** What draws each kind; a kind with none is shown as its words. */
  drawers: Partial<Record<DrawnKind, Drawer>>;
}

function words(text: string): Drawing {
  const element = document.createElement('pre');
  const code = document.createElement('code');
  element.append(code);
  const update = (next: string): void => {
    code.textContent = next;
  };
  update(text);
  return { element, update };
}

class DrawnView implements NodeView {
  readonly dom = document.createElement('div');
  private readonly drawing: Drawing;
  private readonly watch: MutationObserver | null = null;

  constructor(
    private node: ProseNode,
    drawers: DrawnBlockOptions['drawers'],
    host: DrawnHost,
    text: HTMLElement,
  ) {
    const kind = drawnKind(String(node.attrs['info']));
    this.dom.className = 'vv-drawn';
    if (kind) this.dom.dataset['kind'] = kind;
    this.drawing = ((kind && drawers[kind]) || words)(String(node.attrs['text']), host);
    this.dom.append(this.drawing.element);
    const lock = this.drawing.lock;
    if (!lock) return;
    this.watch = new MutationObserver(() => lock(!host.editable()));
    this.watch.observe(text, { attributes: true, attributeFilter: ['contenteditable'] });
    lock(!host.editable());
  }

  update(node: ProseNode): boolean {
    if (node.type !== this.node.type || drawnKind(String(node.attrs['info'])) !== drawnKind(String(this.node.attrs['info']))) return false;
    const changed = node.attrs['text'] !== this.node.attrs['text'];
    this.node = node;
    if (changed) this.drawing.update(String(node.attrs['text']));
    return true;
  }

  /** The drawing takes its own clicks and keys. */
  stopEvent(event: Event): boolean {
    return event.target instanceof globalThis.Node && this.drawing.element.contains(event.target) && !event.type.startsWith('drag');
  }

  ignoreMutation(): boolean {
    return true;
  }

  destroy(): void {
    this.watch?.disconnect();
    this.drawing.destroy?.();
  }
}

export const DrawnBlock = Node.create<DrawnBlockOptions>({
  name: DRAWN,
  group: 'block',
  atom: true,
  selectable: true,
  draggable: false,
  addOptions() {
    return { drawers: {} };
  },
  addAttributes() {
    return {
      [BLOCK_ID]: { default: null, rendered: false },
      info: { default: '', rendered: false },
      text: { default: '', rendered: false },
    };
  },
  parseHTML: () => [],
  renderHTML: ({ node }) => ['pre', { class: 'vv-drawn' }, String(node.attrs['text'])],
  addNodeView() {
    const { drawers } = this.options;
    return ({ node, getPos, editor }) => new DrawnView(node, drawers, hostOf(editor, getPos), editor.view.dom);
  },
  addKeyboardShortcuts() {
    return { Enter: () => openSelected(this.editor) };
  },
});

/** ↵ on a drawn block the arrows have reached opens it to be filled in. */
function openSelected(editor: Editor): boolean {
  const { selection } = editor.state;
  if (!(selection instanceof NodeSelection) || selection.node.type.name !== DRAWN || !editor.isEditable) return false;
  const dom = editor.view.nodeDOM(selection.from);
  const drawing = dom instanceof HTMLElement ? dom.firstElementChild : null;
  drawing?.dispatchEvent(new CustomEvent('vv-open'));
  return drawing !== null;
}

function hostOf(editor: Editor, getPos: () => number | undefined): DrawnHost {
  let written: number | undefined;
  return {
    write: (text, run) => {
      const at = getPos();
      const node = at === undefined ? null : editor.state.doc.nodeAt(at);
      if (at === undefined || !node || !editor.isEditable || node.attrs['text'] === text) return;
      const tr = editor.state.tr.setNodeMarkup(at, undefined, { ...node.attrs, text });
      if (run !== undefined) {
        if (run !== written) closeHistory(tr);
        tr.setTime(run);
        written = run;
      }
      editor.view.dispatch(tr);
    },
    editable: () => editor.isEditable,
    leave: () => {
      const at = getPos();
      if (at !== undefined) editor.commands.focus(at + 1);
    },
  };
}
