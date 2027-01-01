// Plain TypeScript, no framework: how a closed entry of the Cuaderno says itself in a row (Cuaderno): a short title,
// a description of one or two lines that does not say the title again, and the parts it affects.
import { es } from '../../copy/es';
import type { BranchNode } from '../../engine/bindings';

/** The longest a title taken from an entry's text runs whole; a longer one stops at a comma before `TITLE_CUT`. */
const TITLE_MAX = 80;
const TITLE_CUT = 96;
/** The least a title keeps before it may stop, so that it never stops at «En 11 (I)». */
const TITLE_MIN = 24;
/** About two lines of the description in the column of the page; a longer one ends at a word with «…». */
const DESCRIPTION_MAX = 200;
/** What opens and closes an aside or a quote: a stop inside one is not where a sentence or a clause ends. */
const OPENERS = '(«“[';
const CLOSERS = ')»”]';
/** A day in words, «13 de diciembre», with the year that may follow it. */
const DAY = /\b\d{1,2} de [a-záéíóúñ]+\b/i;
const DAY_AND_YEAR = /(\b\d{1,2} de [a-záéíóúñ]+) de \d{4}\b/gi;

/** A title and what the text says after it. */
export interface TitledText {
  readonly title: string;
  readonly rest: string;
}

/** Whether a title is one an older bring-in cut from the text: it ends in an ellipsis. */
export function isCutTitle(title: string): boolean {
  return /(?:…|\.\.\.)$/.test(title.trim());
}

/** A title without the ellipsis a cut left at its end. */
export function withoutEllipsis(title: string): string {
  return title.trim().replace(/\s*(?:…|\.\.\.)$/, '');
}

/** A day said without its year, which the meta line already gives: «del 13 de diciembre de 2026» becomes «del 13 de diciembre». */
export function withoutYear(text: string): string {
  return text.replace(DAY_AND_YEAR, '$1');
}

/**
 * A short title taken from a text, and what follows it. The title is the first sentence (up to «.», «:» or «;» outside
 * brackets and quotes) without its asides between brackets, its clauses that only say when («retocada el 9 de
 * diciembre en la última lectura») and the years of its days, and when that runs long, its first clauses. The clauses
 * left out of a long title open what follows it; the dated asides are left to the entry itself.
 */
export function titleFromText(text: string): TitledText {
  const flat = text.replace(/\s+/g, ' ').trim();
  const end = sentenceEnd(flat);
  const clauses = splitClauses(withoutAsides(flat.slice(0, end)))
    .map(withoutYear)
    .filter((clause, at) => at === 0 || !DAY.test(clause));
  const count = titleClauses(clauses);
  const left = clauses.slice(count).join(', ');
  const after = flat.slice(end + 1).trim();
  const rest = left ? `${left}${flat.charAt(end) || '.'} ${after}` : after;
  return { title: clauses.slice(0, count).join(', '), rest: rest.trim() };
}

/** The description of a row: the text from where its title leaves it, with a capital, and at most about two lines. */
export function description(text: string): string | null {
  const flat = text.replace(/^[\s.,;:]+/, '').trim();
  if (!flat) return null;
  const capital = `${flat.charAt(0).toLocaleUpperCase('es')}${flat.slice(1)}`;
  if (capital.length <= DESCRIPTION_MAX) return capital;
  const cut = capital.lastIndexOf(' ', DESCRIPTION_MAX);
  return `${capital.slice(0, cut > 0 ? cut : DESCRIPTION_MAX).replace(/[\s,;:.]+$/, '')}…`;
}

/**
 * The parts a text names the way the author writes them, «8 (III)» or «12 IV», that the work has: each by the number of
 * its chapter and its own, in the order the text names them.
 */
export function partsNamed(text: string, nodes: readonly BranchNode[]): string[] {
  const known = partsByNumber(nodes);
  const found: string[] = [];
  for (const match of text.matchAll(/\b(\d{1,3}) ?(?:\(([IVXLC]{1,6})\)|([IVXLC]{1,6})\b)/g)) {
    const name = `${match[1] ?? ''} (${match[2] ?? match[3] ?? ''})`;
    if (known.has(name) && !found.includes(name)) found.push(name);
  }
  return found;
}

/** How a list names a part of the work in short, «8 (I)»: the number of what holds it and its own; else its label. */
export function partName(node: BranchNode, nodes: readonly BranchNode[]): string {
  const parent = nodes.find((other) => other.id === node.parentId);
  return node.level.numerals === 'romanParenthesized' && node.numberText && !node.title && parent?.numberText
    ? `${parent.numberText} (${node.numberText})`
    : node.label;
}

/** The parts as a sentence lists them: «8 (III), 9 (I) y 9 (II)». */
export function partList(names: readonly string[]): string {
  const unique = [...new Set(names)];
  if (unique.length < 2) return unique[0] ?? '';
  return `${unique.slice(0, -1).join(', ')}${es.notebook.standing.and}${unique[unique.length - 1] ?? ''}`;
}

function partsByNumber(nodes: readonly BranchNode[]): Set<string> {
  return new Set(nodes.map((node) => partName(node, nodes)).filter((name) => /^\d+ \([IVXLC]+\)$/.test(name)));
}

/** How many of the first clauses make the title: as many as fit, and a second one when the first is too short alone. */
function titleClauses(clauses: readonly string[]): number {
  const length = (count: number): number => clauses.slice(0, count).join(', ').length;
  let count = 1;
  while (count < clauses.length && (length(count + 1) <= TITLE_MAX || (length(count) < TITLE_MIN && length(count + 1) <= TITLE_CUT))) {
    count += 1;
  }
  return count;
}

/** Where the first sentence ends: its «.», «:» or «;» outside brackets and quotes, or the end of the text. */
function sentenceEnd(text: string): number {
  let depth = 0;
  for (let at = 0; at < text.length; at += 1) {
    const char = text.charAt(at);
    if (OPENERS.includes(char)) depth += 1;
    else if (CLOSERS.includes(char)) depth = Math.max(0, depth - 1);
    else if (depth === 0 && endsSentence(text, at)) return at;
  }
  return text.length;
}

function endsSentence(text: string, at: number): boolean {
  const char = text.charAt(at);
  const next = text.slice(at + 1, at + 3);
  if (char === ':' || char === ';') return next.startsWith(' ') || next === '';
  return char === '.' && (next === '' || /^ [A-ZÁÉÍÓÚÑ«¿¡"“]/.test(next));
}

/** The clauses of a sentence, split at its commas outside brackets and quotes. */
function splitClauses(sentence: string): string[] {
  const clauses: string[] = [];
  let depth = 0;
  let from = 0;
  for (let at = 0; at < sentence.length; at += 1) {
    const char = sentence.charAt(at);
    if (OPENERS.includes(char)) depth += 1;
    else if (CLOSERS.includes(char)) depth = Math.max(0, depth - 1);
    else if (char === ',' && depth === 0) {
      clauses.push(sentence.slice(from, at).trim());
      from = at + 1;
    }
  }
  clauses.push(sentence.slice(from).trim());
  return clauses.filter(Boolean);
}

/** A sentence without its asides between brackets: «(borrador sin leer por Ria)» goes, «(II)» stays. */
function withoutAsides(sentence: string): string {
  return sentence
    .replace(/\s*\([^()]*\s[^()]*\)/g, '')
    .replace(/\s+([,;:.])/g, '$1')
    .replace(/[\s,;:]+$/, '')
    .trim();
}
