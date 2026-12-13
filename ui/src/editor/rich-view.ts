// A heading, list, quote, table or code block drawn to be read, as the editor draws it, with nothing to edit: the version
// a reader shows and what two versions differ in. Plain TypeScript over the DOM; the engine's block is all it needs.
import type { RichBlock, RichItem, Run } from '../engine/bindings';

function element<K extends keyof HTMLElementTagNameMap>(tag: K, ...children: (Node | string)[]): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.append(...children);
  return node;
}

/** A run of text wrapped in the marks it carries, inside out as the editor nests them. */
function runNode(run: Run): Node {
  let node: Node = document.createTextNode(run.text);
  const wraps: [boolean, keyof HTMLElementTagNameMap][] = [[run.code, 'code'], [run.strike, 's'], [run.italic, 'em'], [run.bold, 'strong']];
  for (const [on, tag] of wraps) if (on) node = element(tag, node);
  if (!run.link) return node;
  // The address is a tooltip, not a href: a version is read, and a click must not take the window anywhere.
  const link = element('a', node);
  link.className = 'vv-link';
  link.title = run.link;
  return link;
}

function runsNodes(runs: readonly Run[]): Node[] {
  return runs.filter((run) => run.text.length > 0).map(runNode);
}

function itemNode(item: RichItem, task: boolean): HTMLElement {
  const content = item.content.map(richElement);
  if (!task) return element('li', ...content);
  const box = element('input');
  box.type = 'checkbox';
  box.disabled = true;
  box.checked = item.checked === true;
  const item_ = element('li', element('label', box), element('div', ...content));
  item_.dataset['type'] = 'taskItem';
  item_.dataset['checked'] = String(item.checked === true);
  return item_;
}

function listNode(block: Extract<RichBlock, { type: 'list' }>): HTMLElement {
  const task = block.list === 'task';
  const items = block.items.map((item) => itemNode(item, task));
  if (block.list === 'ordered') {
    const list = element('ol', ...items);
    if (block.start !== 1) list.start = block.start;
    return list;
  }
  const list = element('ul', ...items);
  if (task) list.dataset['type'] = 'taskList';
  return list;
}

function tableNode(block: Extract<RichBlock, { type: 'table' }>): HTMLElement {
  const row = (cells: readonly (readonly Run[])[], tag: 'th' | 'td'): HTMLElement => element('tr', ...cells.map((runs) => element(tag, element('p', ...runsNodes(runs)))));
  return element('table', element('tbody', row(block.header, 'th'), ...block.rows.map((cells) => row(cells, 'td'))));
}

/** The element a rich block is drawn as. */
export function richElement(block: RichBlock): HTMLElement {
  switch (block.type) {
    case 'paragraph':
      return element('p', ...runsNodes(block.runs));
    case 'heading':
      return element(`h${Math.min(6, Math.max(1, block.level))}` as 'h1', ...runsNodes(block.runs));
    case 'list':
      return listNode(block);
    case 'quote':
      return element('blockquote', ...block.content.map(richElement));
    case 'table':
      return tableNode(block);
    case 'code':
      return element('pre', element('code', block.text));
  }
}
