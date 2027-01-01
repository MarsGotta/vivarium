// Turning a block into another kind from its handle's menu («Convertir en»). Only the kinds that lose nothing are offered, and
// every step moves the words without typing them again: their marks, links and comments stay where they are.
import { closeHistory } from '@tiptap/pm/history';
import { Fragment, type Node as ProseNode, Slice } from '@tiptap/pm/model';
import type { EditorState, Transaction } from '@tiptap/pm/state';
import { ReplaceAroundStep } from '@tiptap/pm/transform';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import type { InsertId } from '../rules/writing/insert';
import { BULLET_LIST, DETAILS, DETAILS_CONTENT, DETAILS_SUMMARY, HEADING, LIST_ITEM, ORDERED_LIST, QUOTE, TASK_ITEM, TASK_LIST } from '../rules/writing/rich';
import { NOTICE } from './insert-run';

/** The kinds a block can be turned into, in the order of the menu. */
export const FORMS = ['text', 'h1', 'h2', 'h3', 'bullet', 'task', 'details', 'quote', 'notice'] as const satisfies readonly InsertId[];
export type Form = (typeof FORMS)[number];

const LEVELS: Readonly<Partial<Record<Form, number>>> = { h1: 1, h2: 2, h3: 3 };
const LISTS: ReadonlySet<string> = new Set([BULLET_LIST, ORDERED_LIST, TASK_LIST]);
const LINES: ReadonlySet<string> = new Set([PARAGRAPH, HEADING, DETAILS_SUMMARY]);
const ITEMS: ReadonlySet<string> = new Set([LIST_ITEM, TASK_ITEM]);
/** What holds lines and can be taken from around them. */
const HOLDERS: ReadonlySet<string> = new Set([...LISTS, ...ITEMS, QUOTE, DETAILS, DETAILS_CONTENT]);

/** The lines of a block that is nothing but lines; null when it holds more than that, which taking it apart would lose. */
function linesOf(node: ProseNode): ProseNode[] | null {
  if (LINES.has(node.type.name)) return [node];
  // An item of more than one line, one that is ticked, and a heading in a quote are more than a line of text.
  const more = ITEMS.has(node.type.name) && (node.childCount > 1 || node.attrs['checked'] === true);
  if (more || !HOLDERS.has(node.type.name)) return null;
  const lines: ProseNode[] = [];
  for (const child of node.children) {
    const inner = child.type.name === HEADING ? null : linesOf(child);
    if (!inner) return null;
    lines.push(...inner);
  }
  return lines;
}

/** The kinds `block` can be turned into without losing anything; none for a block that only is what it is. */
export function formsOf(block: ProseNode): Form[] {
  const { name } = block.type;
  if (![PARAGRAPH, HEADING, QUOTE, DETAILS, ...LISTS].includes(name)) return [];
  const lines = linesOf(block);
  const single = lines?.length === 1 && !lines[0]!.textContent.includes('\n');
  return FORMS.filter((form) => {
    if (LEVELS[form]) return single;
    return form === 'text' || form === 'bullet' || form === 'task' ? lines !== null : true;
  });
}

/** Puts `open` around what stands between `from` and `to`; its empty place for it is `at` tokens in. */
function around(tr: Transaction, span: { from: number; to: number; gapFrom: number; gapTo: number }, open: Slice, at: number): void {
  tr.step(new ReplaceAroundStep(span.from, span.to, span.gapFrom, span.gapTo, open, at));
}

/** Changes the wrapping of the line at `pos` and leaves its words in their place. */
function rewrap(tr: Transaction, pos: number, open: ProseNode, at: number): void {
  const to = pos + tr.doc.nodeAt(pos)!.nodeSize;
  around(tr, { from: pos, to, gapFrom: pos + 1, gapTo: to - 1 }, new Slice(Fragment.from(open), 0, 0), at);
}

/** Puts the blocks from `from` to `to` inside `open`, whose empty place for them is `at` tokens in. */
function wrap(tr: Transaction, [from, to]: readonly [number, number], open: ProseNode, at: number): void {
  around(tr, { from, to, gapFrom: from, gapTo: to }, new Slice(Fragment.from(open), 0, 0), at);
}

/** The builder of the nodes a conversion needs. */
class Maker {
  constructor(private readonly state: EditorState) {}

  private node(type: string, attrs: Record<string, unknown> | null, ...content: ProseNode[]): ProseNode {
    return this.state.schema.nodes[type]!.create(attrs, content);
  }

  line(level: number | undefined): ProseNode {
    const id = { [BLOCK_ID]: newBlockId() };
    return level ? this.node(HEADING, { ...id, level }) : this.node(PARAGRAPH, id);
  }

  list(task: boolean): ProseNode {
    return this.node(task ? TASK_LIST : BULLET_LIST, { [BLOCK_ID]: newBlockId() }, this.node(task ? TASK_ITEM : LIST_ITEM, null));
  }

  quote(notice: string | null): ProseNode {
    return this.node(QUOTE, { [BLOCK_ID]: newBlockId(), notice });
  }

  details(...content: ProseNode[]): ProseNode {
    return this.node(DETAILS, { [BLOCK_ID]: newBlockId() }, this.node(DETAILS_SUMMARY, null), this.node(DETAILS_CONTENT, null, ...content));
  }
}

/** Takes the fold at `pos` away: its line in sight becomes a paragraph, and what it folded goes under it. */
function unfold(tr: Transaction, pos: number, make: Maker): void {
  const fold = tr.doc.nodeAt(pos)!;
  const inside = pos + 1 + fold.child(0).nodeSize + 1;
  const to = pos + fold.nodeSize;
  // First what it folds goes out, with an empty line left in its place, and then the fold around its line in sight.
  const rest = new Slice(Fragment.from(fold.copy(Fragment.from(fold.child(1).copy(Fragment.from(make.line(undefined)))))), 2, 0);
  around(tr, { from: inside, to, gapFrom: inside, gapTo: to - 2 }, rest, 4);
  const shell = pos + tr.doc.nodeAt(pos)!.nodeSize;
  around(tr, { from: pos, to: shell, gapFrom: pos + 2, gapTo: pos + 2 + fold.child(0).content.size }, new Slice(Fragment.from(make.line(undefined)), 0, 0), 1);
}

/** Leaves the block at `pos` as plain paragraphs and says where the last one ends. */
function toLines(tr: Transaction, pos: number, make: Maker): number {
  const block = tr.doc.nodeAt(pos)!;
  const lines = linesOf(block)?.length ?? 1;
  if (block.type.name === HEADING) rewrap(tr, pos, make.line(undefined), 1);
  if (block.type.name === DETAILS) unfold(tr, pos, make);
  let at = pos;
  for (let line = 0; line < lines; line += 1) {
    while (!tr.doc.nodeAt(at)!.isTextblock) {
      // The first line of what is left goes out of it: the list or the quote goes on under it with the others.
      const range = innermost(tr, at);
      tr.lift(range, 0);
    }
    at += tr.doc.nodeAt(at)!.nodeSize;
  }
  return at;
}

/** The first line inside the block at `pos`, as the range a lift takes. */
function innermost(tr: Transaction, pos: number): NonNullable<ReturnType<ReturnType<ProseNode['resolve']>['blockRange']>> {
  let at = pos;
  while (!tr.doc.nodeAt(at)!.isTextblock) at += 1;
  return tr.doc.resolve(at + 1).blockRange()!;
}

/** Whether a line can be the one in sight of a fold, which the file keeps as words alone. */
function canShow(line: ProseNode): boolean {
  return !line.textContent.includes('\n') && line.childCount <= 1 && (line.firstChild?.marks.length ?? 0) === 0;
}

/** Folds the paragraphs from `pos` to `end`: the first one stays in sight when its words can, and the others go under it. */
function fold(tr: Transaction, pos: number, end: number, make: Maker): void {
  const first = tr.doc.nodeAt(pos)!;
  const next = pos + first.nodeSize;
  if (!first.isTextblock || !canShow(first)) {
    wrap(tr, [pos, end], make.details(), 4);
  } else if (next === end) {
    rewrap(tr, pos, make.details(make.line(undefined)), 2);
  } else {
    wrap(tr, [next, end], make.details(), 4);
    const open = tr.doc.nodeAt(next)!;
    const start = new Slice(Fragment.from(open.copy(Fragment.from(open.child(0).copy(Fragment.empty)))), 0, 2);
    around(tr, { from: pos, to: next + 2, gapFrom: pos + 1, gapTo: next - 1 }, start, 2);
  }
}

/** Makes each paragraph from `pos` to `end` an item of one list. */
function itemise(tr: Transaction, pos: number, end: number, list: ProseNode): void {
  const starts: number[] = [];
  tr.doc.nodesBetween(pos, end, (node, at) => {
    if (node.isTextblock) starts.push(at);
    return false;
  });
  for (const at of starts.reverse()) {
    const to = at + tr.doc.nodeAt(at)!.nodeSize;
    wrap(tr, [at, to], list, 2);
    if (tr.doc.resolve(to + 4).nodeAfter?.type === list.type && at !== starts[0]) tr.join(to + 4);
  }
}

/** Turns the block at `pos` into `form`, in one step of the undo history; null when it cannot be without losing something. */
export function convertBlock(state: EditorState, pos: number, form: Form): Transaction | null {
  const block = state.doc.nodeAt(pos);
  if (!block || !formsOf(block).includes(form) || (form === 'details' && block.type.name === DETAILS)) return null;
  const make = new Maker(state);
  const tr = closeHistory(state.tr);
  if (form === 'quote' || form === 'notice') quoted(tr, pos, form, make);
  else if (form === 'details') fold(tr, pos, inLines(tr, pos, make), make);
  else asLines(tr, pos, form, make);
  return tr.scrollIntoView();
}

/** Leaves the block at `pos` as paragraphs when it is only lines, and a list as it is; where it ends. */
function inLines(tr: Transaction, pos: number, make: Maker): number {
  const block = tr.doc.nodeAt(pos)!;
  return linesOf(block) !== null && !LISTS.has(block.type.name) ? toLines(tr, pos, make) : pos + block.nodeSize;
}

function quoted(tr: Transaction, pos: number, form: 'quote' | 'notice', make: Maker): void {
  const block = tr.doc.nodeAt(pos)!;
  const notice = form === 'notice' ? NOTICE : null;
  if (block.type.name === QUOTE) tr.setNodeMarkup(pos, undefined, { ...block.attrs, notice });
  else wrap(tr, [pos, inLines(tr, pos, make)], make.quote(notice), 1);
}

function asLines(tr: Transaction, pos: number, form: Form, make: Maker): void {
  const end = toLines(tr, pos, make);
  if (form === 'bullet' || form === 'task') itemise(tr, pos, end, make.list(form === 'task'));
  else if (LEVELS[form]) rewrap(tr, pos, make.line(LEVELS[form]), 1);
}
