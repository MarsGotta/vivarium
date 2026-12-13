// The controls of a table: a small bar of Kimen icon buttons that hangs above the table the cursor is in,
// to add or remove a row or a column, or the table.
import { type Editor, Extension } from '@tiptap/core';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';

const copy = es.formatting;

interface Tool {
  icon: string;
  label: string;
  run: (editor: Editor) => void;
}

const TOOLS: readonly Tool[] = [
  { icon: 'between-horizontal-start', label: copy.addRow, run: (editor) => void editor.chain().focus().addRowAfter().run() },
  { icon: 'rows-3', label: copy.removeRow, run: (editor) => void editor.chain().focus().deleteRow().run() },
  { icon: 'between-vertical-start', label: copy.addColumn, run: (editor) => void editor.chain().focus().addColumnAfter().run() },
  { icon: 'columns-3', label: copy.removeColumn, run: (editor) => void editor.chain().focus().deleteColumn().run() },
  { icon: 'trash-2', label: copy.removeTable, run: (editor) => void editor.chain().focus().deleteTable().run() },
];

class TableBar {
  private readonly bar = document.createElement('div');

  constructor(editor: Editor) {
    this.bar.className = 'vv-table-tools';
    this.bar.setAttribute('role', 'toolbar');
    this.bar.setAttribute('aria-label', copy.tableTools);
    this.bar.hidden = true;
    this.bar.addEventListener('mousedown', (event) => event.preventDefault());
    for (const tool of TOOLS) {
      const button = document.createElement('ki-icon-button');
      button.setAttribute('variant', 'quaternary');
      button.setAttribute('size', 'xs');
      button.setAttribute('label', tool.label);
      button.dataset['tool'] = tool.label;
      const icon = document.createElement('ki-icon');
      icon.setAttribute('name', tool.icon);
      button.append(icon);
      button.addEventListener('click', () => tool.run(editor));
      this.bar.append(button);
    }
    document.body.append(this.bar);
  }

  update(view: EditorView): void {
    const { $from } = view.state.selection;
    let table = -1;
    for (let depth = $from.depth; depth > 0; depth -= 1) {
      if ($from.node(depth).type.name === 'table') table = $from.before(depth);
    }
    const dom = table >= 0 ? view.nodeDOM(table) : null;
    if (!(dom instanceof HTMLElement) || !view.hasFocus()) {
      this.bar.hidden = true;
      return;
    }
    const box = dom.getBoundingClientRect();
    this.bar.hidden = false;
    this.bar.style.cssText = `position: fixed; z-index: 20; left: ${Math.round(box.left)}px; top: ${Math.max(4, Math.round(box.top - 34))}px;`;
  }

  destroy(): void {
    this.bar.remove();
  }
}

export const TableTools = Extension.create({
  name: 'tableTools',
  addProseMirrorPlugins() {
    const editor = this.editor;
    return [new Plugin({ key: new PluginKey('vivarium-table-tools'), view: () => new TableBar(editor) })];
  },
});
