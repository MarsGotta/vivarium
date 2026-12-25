/** What the rule reads of one block of a root's text: its words as the file has them and whether it is a heading. */
export interface BlockText {
  readonly id: string;
  readonly text: string;
  readonly heading: boolean;
}

const DEFINITION = /^\[\^([^\]\s]+)\]:/;

/** The labels a block of footnote definitions defines, or none when it holds anything else. */
function defined(text: string): string[] {
  const lines = text.split(/\r?\n/).filter((line) => line.trim());
  const labels = lines.flatMap((line) => DEFINITION.exec(line)?.[1] ?? []);
  return lines.every((line) => DEFINITION.test(line) || /^\s/.test(line)) ? labels : [];
}

function marks(text: string): string[] {
  return Array.from(text.matchAll(/\[\^([^\]\s]+)\](?!:)/g), (found) => found[1] ?? '');
}

/** A kept fact as Vivarium writes it: one line that ends in its own mark. A mark alone stands after a whole block. */
function isFact(block: BlockText, labels: ReadonlySet<string>): boolean {
  const text = block.text.trim();
  if (block.heading || text.includes('\n') || defined(text).length) return false;
  const last = /\[\^([^\]\s]+)\]$/.exec(text);
  return Boolean(last && labels.has(last[1] ?? '') && text.length > last[0].length);
}

/** The facts hidden, and the footnotes nothing left in view points at. */
function factsAndNotes(blocks: readonly BlockText[], labels: ReadonlySet<string>): Set<string> {
  const hidden = new Set(blocks.filter((block) => isFact(block, labels)).map((block) => block.id));
  const inView = new Set(blocks.filter((block) => !hidden.has(block.id) && !defined(block.text).length).flatMap((block) => marks(block.text)));
  for (const block of blocks) {
    const notes = defined(block.text);
    if (notes.length && notes.every((label) => labels.has(label) && !inView.has(label))) hidden.add(block.id);
  }
  return hidden;
}

/** A heading goes with its section when everything under it is shown elsewhere; hers, or one with words of hers, stays. */
function emptied(blocks: readonly BlockText[], hidden: ReadonlySet<string>): string[] {
  return blocks.flatMap((block, at) => {
    if (!block.heading) return [];
    const next = blocks.findIndex((other, index) => index > at && other.heading);
    const section = blocks.slice(at + 1, next < 0 ? undefined : next).filter((other) => !defined(other.text).length);
    return section.length && section.every((other) => hidden.has(other.id)) ? [block.id] : [];
  });
}

/**
 * The blocks a root's page leaves out of its text because it draws them above or beside it: what it keeps from the texts
 * (`labels` are their footnotes), their sources and the headings that are left with nothing. The file keeps them all.
 */
export function shownElsewhere(blocks: readonly BlockText[], labels: ReadonlySet<string>): Set<string> {
  const hidden = factsAndNotes(blocks, labels);
  return new Set([...hidden, ...emptied(blocks, hidden)]);
}
