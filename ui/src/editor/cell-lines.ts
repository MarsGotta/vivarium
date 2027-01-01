// A cell of a table is one line in the file. What would make it more (Enter, a list or a heading typed or pasted in it) is put on
// one line at once, so that what the author sees is what is kept.
import { Fragment, type Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, TextSelection, type Transaction } from '@tiptap/pm/state';
import { PARAGRAPH } from '../rules/writing/blocks';
import { TABLE_CELL, TABLE_HEADER } from '../rules/writing/rich';

/** The marks that turn a line into another block once a space follows them: in a cell they are words. */
const OPENS_BLOCK = /^(?:[-+*]|\d+[.)]|#{1,6}|>|\[[ xX]?\]|```\S*)$/;

const isCell = (node: ProseNode): boolean => node.type.name === TABLE_CELL || node.type.name === TABLE_HEADER;

const isOneLine = (cell: ProseNode): boolean => cell.childCount === 1 && cell.firstChild?.type.name === PARAGRAPH;

/** The cells of a document that hold more than a line, the last one first, for each to be changed without moving the rest. */
function manyLined(doc: ProseNode): { cell: ProseNode; pos: number }[] {
  const found: { cell: ProseNode; pos: number }[] = [];
  doc.descendants((node, pos) => {
    if (!isCell(node)) return !node.isTextblock;
    if (!isOneLine(node)) found.unshift({ cell: node, pos });
    return false;
  });
  return found;
}

/** What a cell holds on one line, a space between what were two, and where in it the place `caret` of the cell is. */
function onOneLine(cell: ProseNode, caret: number): { line: ProseNode[]; caret: number } {
  const { schema } = cell.type;
  const line: ProseNode[] = [];
  let length = 0;
  let last = '';
  let at = -1;
  const add = (node: ProseNode): void => {
    line.push(node);
    length += node.nodeSize;
    last = node.text?.slice(-1) ?? 'x';
  };
  cell.descendants((block, pos) => {
    if (!block.isTextblock) return true;
    if (length > 0 && last !== ' ') add(schema.text(' '));
    const inside = caret - pos - 1;
    if (inside >= 0 && inside <= block.content.size) at = length + inside;
    // A line break of code or of a verse is one character, and so is the space it becomes.
    block.forEach((child) => add(child.isText ? schema.text((child.text ?? '').replace(/\n/g, ' '), child.marks) : child));
    return false;
  });
  return { line, caret: at < 0 ? length : at };
}

/** What was typed in a cell to open a block, when that is what made it another: the marks and their space, which stay as words. */
function typedMarks(before: ProseNode | null, cell: ProseNode): string {
  if (!before || !isCell(before) || !isOneLine(before)) return '';
  const words = cell.textContent;
  if (!before.textContent.endsWith(words)) return '';
  const marks = before.textContent.slice(0, before.textContent.length - words.length).trimEnd();
  return OPENS_BLOCK.test(marks) ? `${marks} ` : '';
}

function oneLineEach(before: EditorState, state: EditorState): Transaction | null {
  const cells = manyLined(state.doc);
  if (cells.length === 0) return null;
  const { tr, schema, selection } = state;
  let caret: number | null = null;
  for (const { cell, pos } of cells) {
    const start = pos + 1;
    const holds = selection.empty && selection.from >= start && selection.from <= start + cell.content.size;
    const marks = typedMarks(before.doc.content.size > pos ? before.doc.nodeAt(pos) : null, cell);
    const { line, caret: place } = onOneLine(cell, selection.from - start);
    const words = marks ? [schema.text(marks), ...line] : line;
    tr.replaceWith(start, start + cell.content.size, schema.nodes[PARAGRAPH]!.create(null, Fragment.fromArray(words)));
    if (holds) caret = start + 1 + marks.length + place;
    else if (caret !== null) caret = tr.mapping.maps.at(-1)!.map(caret);
  }
  return caret === null ? tr : tr.setSelection(TextSelection.create(tr.doc, caret));
}

export function cellLines(): Plugin {
  return new Plugin({
    key: new PluginKey('vivarium-cell-lines'),
    appendTransaction: (changes, before, state) => (changes.some((tr) => tr.docChanged) ? oneLineEach(before, state) : null),
  });
}
