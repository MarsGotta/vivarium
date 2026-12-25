// The editor's headings, lists, quotes, tables, code and the marks beyond bold and italic. Each block
// at the top of the document remembers the id of the block of the file it came from, like a paragraph.
import type { AnyExtension } from '@tiptap/core';
import Blockquote from '@tiptap/extension-blockquote';
import Code from '@tiptap/extension-code';
import CodeBlock from '@tiptap/extension-code-block';
import Heading from '@tiptap/extension-heading';
import Link from '@tiptap/extension-link';
import { BulletList, ListItem, ListKeymap, OrderedList, TaskItem, TaskList } from '@tiptap/extension-list';
import Strike from '@tiptap/extension-strike';
import { Table, TableCell, TableHeader, TableRow } from '@tiptap/extension-table';
import { es, fill } from '../copy/es';
import { BLOCK_ID } from '../rules/blocks';
import { Details, DetailsContent, DetailsSummary } from './details-node';
import { DrawnBlock, type DrawnBlockOptions } from './drawn-node';
import { TableBlock, tablePlugin } from './table-tools';

const ID = { default: null, rendered: false };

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

const IdentifiedOrderedList = OrderedList.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

const IdentifiedTaskList = TaskList.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID };
  },
});

/** A quote, or a notice when the file says of which kind it is. */
const IdentifiedQuote = Blockquote.extend({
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

/** A table keeps the alignment its columns had in the file, even though the editor draws none. */
const IdentifiedTable = Table.extend({
  addAttributes() {
    return { ...this.parent?.(), [BLOCK_ID]: ID, align: { default: [], rendered: false } };
  },
  addNodeView() {
    return ({ node, editor, getPos }) => new TableBlock(node, editor, getPos);
  },
  addProseMirrorPlugins() {
    return [...(this.parent?.() ?? []), tablePlugin()];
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
    ListItem,
    TaskItem.configure({ nested: true, a11y: { checkboxLabel: ({ textContent }) => (textContent ? fill(es.formatting.task, { text: textContent }) : es.formatting.emptyTask) } }),
    ListKeymap,
    IdentifiedQuote,
    Details,
    DetailsSummary,
    DetailsContent,
    DrawnBlock.configure({ drawers }),
    IdentifiedCodeBlock,
    IdentifiedTable.configure({ resizable: false }),
    TableRow,
    TableHeader,
    TableCell,
    Strike,
    InlineCode,
    QuietLink,
  ];
}
