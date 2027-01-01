// The editor's headings, lists, quotes, tables, code and the marks beyond bold and italic. Each block
// at the top of the document remembers the id of the block of the file it came from, like a paragraph.
import { type AnyExtension, InputRule, Node, mergeAttributes } from '@tiptap/core';
import Blockquote from '@tiptap/extension-blockquote';
import Code from '@tiptap/extension-code';
import CodeBlock from '@tiptap/extension-code-block';
import Heading from '@tiptap/extension-heading';
import Link from '@tiptap/extension-link';
import { BulletList, ListItem, ListKeymap, OrderedList, TaskItem, TaskList } from '@tiptap/extension-list';
import Strike from '@tiptap/extension-strike';
import { Table, TableCell, TableHeader, TableRow } from '@tiptap/extension-table';
import { Plugin } from '@tiptap/pm/state';
import { es, fill } from '../copy/es';
import { BLOCK_ID } from '../rules/writing/blocks';
import { VERSE } from '../rules/writing/rich';
import { cellLines } from './cell-lines';
import { Details, DetailsContent, DetailsSummary } from './details-node';
import { DrawnBlock, type DrawnBlockOptions } from './drawn-node';
import { TableBlock, tablePlugin } from './table-tools';
import { markedBy } from './typed-marks';

const ID = { default: null, rendered: false };

/**
 * What a quote or an item of a list can hold: what the file can say inside one. A picture and a block the editor only shows are
 * lines of the file on their own, and one taken into a quote would be lost when the text is saved.
 */
const HELD = '(paragraph | heading | bulletList | orderedList | taskList | blockquote | table | codeBlock | details | drawnBlock | verseBlock)';

const HoldingItem = ListItem.extend({ content: `paragraph ${HELD}*` });

const HoldingTask = TaskItem.extend({ content: `paragraph ${HELD}*` });

const IdentifiedHeading = Heading.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

const IdentifiedBulletList = BulletList.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

/** Only a number a file can hold opens a list, typed or pasted: «D. Theo» and a line with a telephone are words. */
const IdentifiedOrderedList = OrderedList.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
  addInputRules() {
    return (this.parent?.() ?? []).map(({ handler }) => new InputRule({ find: /^(\d{1,9})\.\s$/, handler }));
  },
  addProseMirrorPlugins() {
    const isNumbered = (event: ClipboardEvent) => /^\s*\d{1,9}[.)]\s/.test(event.clipboardData?.getData('text/plain') ?? '');
    return (this.parent?.() ?? []).map(
      (plugin) => new Plugin({ props: { handlePaste: (view, event, slice) => isNumbered(event) && plugin.props.handlePaste?.call(plugin, view, event, slice) } }),
    );
  },
});

const IdentifiedTaskList = TaskList.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

/** A quote, or a notice when the file says of which kind it is. */
const IdentifiedQuote = Blockquote.extend({
  content: `${HELD}+`,
  addAttributes() {
    const notice = {
      default: null,
      parseHTML: (element: HTMLElement) => element.getAttribute('data-notice'),
      renderHTML: (attrs: Record<string, unknown>) => (attrs['notice'] ? { 'data-notice': attrs['notice'] } : {}),
    };
    return { ...this.parent?.(), [BLOCK_ID]: ID, notice };
  },
});

const IdentifiedCodeBlock = CodeBlock.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

/** A stanza of verse: a newline in its text is the end of a verse, so it is read and drawn as it stands. */
const VerseBlock = Node.create({
  name: VERSE,
  group: 'block',
  content: 'inline*',
  whitespace: 'pre',
  defining: true,
  addAttributes() {
    return { [BLOCK_ID]: ID };
  },
  parseHTML() {
    return [{ tag: 'p.vv-stanza', priority: 100, preserveWhitespace: 'full' }];
  },
  renderHTML({ HTMLAttributes }) {
    return ['p', mergeAttributes(HTMLAttributes, { class: 'vv-stanza' }), 0];
  },
});

/**
 * A file has no merged cells: one that is pasted keeps its words in its first place, and the others it took are empty cells. A page
 * may give one more columns than its table has: those are left out.
 */
function unmerged(table: HTMLTableElement): HTMLTableElement {
  const rows = [...table.rows];
  const taken = new Set<unknown>();
  let width = 0;
  rows.forEach((row, at) => {
    for (let column = 0; column < row.cells.length; column += 1) {
      const cell = row.cells[column]!;
      if (taken.has(cell)) continue;
      width = Math.max(width, column + 1);
      const { colSpan, rowSpan } = cell;
      cell.colSpan = 1;
      cell.rowSpan = 1;
      rows.slice(at, at + rowSpan).forEach((below, down) => {
        const own = down === 0 ? 1 : 0;
        const empty = Array.from({ length: colSpan - own }, () => cell.cloneNode(false));
        const next = below.cells[column + own];
        if (next) next.before(...empty);
        else below.append(...empty);
        empty.forEach((one) => taken.add(one));
      });
    }
  });
  for (const row of rows) [...row.cells].slice(width).forEach((cell) => cell.remove());
  return table;
}

/** A table keeps the alignment its columns had in the file, even though the editor draws none. */
const IdentifiedTable = Table.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID, align: { default: [], rendered: false } };
  },
  parseHTML: () => [{ tag: 'table', contentElement: (table) => unmerged(table as HTMLTableElement) }],
  addNodeView() {
    return ({ node, editor, getPos }) => new TableBlock(node, editor, getPos);
  },
  addProseMirrorPlugins() {
    return [...(this.parent?.() ?? []), tablePlugin(), cellLines()];
  },
});

/** Code may carry bold, italic or a link, as a file can hold `**`code`**`. */
const InlineCode = Code.extend({ excludes: '' });

const QuietLink = Link.configure({ openOnClick: false, autolink: false, linkOnPaste: false, HTMLAttributes: { class: 'vv-link', rel: null, target: null } });

/** Every extension for the blocks and marks beyond a paragraph. */
export function richExtensions(drawers: DrawnBlockOptions['drawers'] = {}): AnyExtension[] {
  return [
    IdentifiedHeading,
    IdentifiedBulletList,
    IdentifiedOrderedList,
    IdentifiedTaskList,
    HoldingItem,
    HoldingTask.configure({ nested: true, a11y: { checkboxLabel: ({ textContent }) => (textContent ? fill(es.formatting.task, { text: textContent }) : es.formatting.emptyTask) } }),
    ListKeymap,
    IdentifiedQuote,
    Details,
    DetailsSummary,
    DetailsContent,
    DrawnBlock.configure({ drawers }),
    VerseBlock,
    IdentifiedCodeBlock,
    IdentifiedTable.configure({ resizable: false }),
    TableRow,
    TableHeader,
    TableCell,
    markedBy(Strike, '~~'),
    InlineCode,
    QuietLink,
  ];
}
