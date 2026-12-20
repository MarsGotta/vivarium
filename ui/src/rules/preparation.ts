// Plain TypeScript, no framework: what the Preparar card says of the plan, of who comes out and of what to practise.
import type { BranchNode, PreparationRoot, RootCatalogue } from '../engine/bindings';
import { markdownLine } from './markdown';

/** A paragraph or a list item of a plan, with the bold words it opens with when it opens with some («**Cuándo.** …»). */
export interface PlanBlock {
  readonly lead: string | null;
  readonly text: string;
}

const LEAD = /^\*\*(.+?)\*\*\s*(.*)$/s;
const ITEM = /^(?:[-*+]|\d+[.)])\s+/;
/** What is not a paragraph of the plan: a heading, a quote, a table, code or a comment. */
const NOT_PROSE = /^(?:#|>|\||```|~~~|<!--)/;

/** The pieces of one chunk of the plan between blank lines: the chunk itself, or each item when it is a list. */
function pieces(chunk: string): string[] {
  if (!chunk || NOT_PROSE.test(chunk)) return [];
  const items = ITEM.test(chunk) ? chunk.split(/\n(?=(?:[-*+]|\d+[.)])\s)/) : [chunk];
  return items.map((item) => item.replace(ITEM, '').replace(/\s*\n\s*/g, ' ').trim()).filter(Boolean);
}

/** The plan's paragraphs and list items in order, with their marks; headings, quotes, tables and code are left out. */
export function planBlocks(markdown: string): PlanBlock[] {
  return markdown.replace(/\r\n?/g, '\n').split(/\n\s*\n/).flatMap((chunk) => pieces(chunk.trim())).map((piece) => {
    const lead = LEAD.exec(piece);
    return lead ? { lead: markdownLine(lead[1]).replace(/[.:]\s*$/, ''), text: lead[2].trim() } : { lead: null, text: piece };
  });
}

/** The first sentences of a text, at most `count`. */
export function firstSentences(text: string, count = 2): string {
  const sentences = [...new Intl.Segmenter('es', { granularity: 'sentence' }).segment(text)].map((part) => part.segment.trim()).filter(Boolean);
  return sentences.slice(0, count).join(' ');
}

/** How a plan names a part in the words its items open with: «18 (I)» for «Parte (I)» of chapter 18, then the part's own label. */
export function partNames(nodes: readonly BranchNode[], id: string | null | undefined): string[] {
  const node = nodes.find((candidate) => candidate.id === id);
  if (!node) return [];
  const parent = nodes.find((candidate) => candidate.id === node.parentId);
  const numeral = /\(([^)]+)\)\s*$/.exec(node.label)?.[1];
  return [...(parent?.numberText && numeral ? [`${parent.numberText} (${numeral})`] : []), node.label];
}

/**
 * The plan in one or two sentences, without its marks: the item the engine found for the open part by the outline's own
 * recognizer («Parte (II)», «18 (I)», however the plan writes it), else an item whose lead holds one of the part's names,
 * otherwise the plan's first paragraph that opens with no field («**Cuándo.** …»), and only then its first one.
 */
export function planExcerpt(plan: string | null | undefined, names: readonly string[], partItem: string | null | undefined = null): string {
  if (partItem?.trim()) return firstSentences(markdownLine(partItem));
  const blocks = planBlocks(plan ?? '');
  const own = names.map((name) => blocks.find((block) => block.lead?.includes(name))).find(Boolean);
  const chosen = own ?? blocks.find((block) => block.lead === null) ?? blocks[0];
  return chosen ? firstSentences(markdownLine(chosen.text || chosen.lead || '')) : '';
}

/**
 * The plan's sentence as the folded line says it: without what it says in parentheses, and down to its first clause when it
 * is longer than `room`. It is never cut inside a parenthesis or a word, and it carries no «…»: the line cuts once, at its end.
 */
export function planClause(sentence: string, room: number): string {
  const plain = sentence.replace(/\s*\([^)]*\)/g, '').replace(/\s+([,.;:])/g, '$1').trim();
  if (plain.length <= room) return plain.replace(/[.;:]$/, '');
  const clause = /^(.+?)[,;:](\s|$)/.exec(plain)?.[1] ?? plain;
  return clause.replace(/[.;:]$/, '');
}

/** A list of names in Spanish: «Anya, Elise y Lisbeth»; past `limit` names, «Anya, Elise, Grace y 7 más». */
export function namesList(names: readonly string[], limit = Infinity): string {
  if (names.length > limit) return `${names.slice(0, limit).join(', ')} y ${names.length - limit} más`;
  return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} y ${names.at(-1)}`;
}

/**
 * Who comes out in the part: the roots of the kinds a relation joins (the kit's people) that its text mentions, or, while it
 * mentions none, the ones its plan names. Without the catalogue every mentioned root counts.
 */
export function castOf(roots: readonly PreparationRoot[], catalogue: RootCatalogue | undefined): PreparationRoot[] {
  const people = catalogue ? new Set(catalogue.roots.filter((root) => catalogue.types.some((kind) => kind.id === root.typeId && kind.relationMember)).map((root) => root.name)) : null;
  const eligible = roots.filter((root) => !people || people.has(root.name));
  const mentioned = eligible.filter((root) => root.mentioned);
  return mentioned.length ? mentioned : eligible.filter((root) => root.planned);
}

/** The name a root is called by in a line: its first word when that word is one of its aliases («Anya» for Anya Butler), else its name. */
export function shortName(name: string, catalogue: RootCatalogue | undefined): string {
  const first = name.split(/\s+/)[0] ?? name;
  const root = catalogue?.roots.find((candidate) => candidate.name === name);
  return root?.aliases.some((alias) => alias.toLocaleLowerCase('es') === first.toLocaleLowerCase('es')) ? first : name;
}

/** What to practise, as the line says it: the guide's «now» paragraph, or the guide's first paragraph when it has none. */
export function practiceLine(now: string | null | undefined, guide: string | null | undefined): string {
  const source = now ?? planBlocks(guide ?? '')[0]?.text ?? '';
  return markdownLine(source);
}
