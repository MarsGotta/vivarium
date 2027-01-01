// A table as it is drawn (InsertarBloques «Tabla»): its cells, and under them «Fila» and «Columna» to make it bigger. While the
// cursor is in it, the same foot takes away the row or the column it is on, or the whole table.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type NodeView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { TABLE } from '../rules/writing/rich';

const copy = es.formatting;

/** From the end of a table to the end of the text of its last cell: the paragraph, the cell, the row and the table. */
const LAST_CELL = 4;

type Tool = 'addRowAfter' | 'addColumnAfter' | 'deleteRow' | 'deleteColumn' | 'deleteTable';

const REMOVE: readonly { icon: string; label: string; tool: Tool }[] = [
  { icon: 'rows-3', label: copy.removeRow, tool: 'deleteRow' },
  { icon: 'columns-3', label: copy.removeColumn, tool: 'deleteColumn' },
  { icon: 'trash-2', label: copy.removeTable, tool: 'deleteTable' },
];

function glyph(name: string): HTMLElement {
  const icon = document.createElement('ki-icon');
  icon.setAttribute('name', name);
  icon.setAttribute('aria-hidden', 'true');
  return icon;
}

export class TableBlock implements NodeView {
  readonly dom = document.createElement('div');
  readonly contentDOM = document.createElement('tbody');
  private readonly foot = document.createElement('div');

  constructor(
    private node: ProseNode,
    private readonly editor: Editor,
    private readonly getPos: () => number | undefined,
  ) {
    const table = document.createElement('table');
    table.append(this.contentDOM);
    this.dom.className = 'vv-table';
    this.foot.className = 'vv-table-foot';
    this.foot.contentEditable = 'false';
    this.foot.setAttribute('role', 'toolbar');
    this.foot.setAttribute('aria-label', copy.tableTools);
    // The caret stays in its cell: the foot acts on the table and is never written in.
    this.foot.addEventListener('mousedown', (event) => event.preventDefault());
    this.foot.append(this.adds(copy.row, copy.addRow, 'addRowAfter'), this.adds(copy.column, copy.addColumn, 'addColumnAfter'), ...REMOVE.map((tool) => this.removes(tool)));
    this.dom.append(table, this.foot);
  }

  private adds(label: string, title: string, tool: Tool): HTMLElement {
    const button = document.createElement('button');
    button.type = 'button';
    button.title = title;
    button.dataset['tool'] = tool;
    button.append(glyph('plus'), label);
    button.addEventListener('click', () => this.run(tool));
    return button;
  }

  private removes({ icon, label, tool }: (typeof REMOVE)[number]): HTMLElement {
    const button = document.createElement('ki-icon-button');
    button.setAttribute('variant', 'quaternary');
    button.setAttribute('size', 'xs');
    button.setAttribute('label', label);
    button.dataset['tool'] = tool;
    button.append(glyph(icon));
    button.addEventListener('click', () => this.run(tool));
    return button;
  }

  /** Where the cursor is in this table, or at its end when it is somewhere else. */
  private run(tool: Tool): void {
    const pos = this.getPos();
    if (pos === undefined || !this.editor.isEditable) return;
    const { from } = this.editor.state.selection;
    const inside = from > pos && from < pos + this.node.nodeSize;
    const chain = this.editor.chain().focus();
    if (!inside) chain.setTextSelection(pos + this.node.nodeSize - LAST_CELL);
    chain[tool]().run();
  }

  update(node: ProseNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    return true;
  }

  ignoreMutation(mutation: MutationRecord | { type: 'selection'; target: Node }): boolean {
    return mutation.type !== 'selection' && !this.contentDOM.contains(mutation.target);
  }

  stopEvent(event: Event): boolean {
    return event.target instanceof Node && this.foot.contains(event.target);
  }
}

/** Marks the table the cursor is in, for its foot to offer what takes away. */
function marked({ doc, selection }: EditorState): DecorationSet | null {
  const { $from } = selection;
  for (let depth = $from.depth; depth > 0; depth -= 1) {
    if ($from.node(depth).type.name !== TABLE) continue;
    const pos = $from.before(depth);
    return DecorationSet.create(doc, [Decoration.node(pos, pos + $from.node(depth).nodeSize, { class: 'vv-table-active' })]);
  }
  return null;
}

export function tablePlugin(): Plugin {
  return new Plugin({ key: new PluginKey('vivarium-table'), props: { decorations: marked } });
}
