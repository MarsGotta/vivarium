// Plain TypeScript, no framework: what a property of a root says, from which branch, and how paths are written in a root's file.
import type { BranchNode, PropertyValueView, PropertyView, SinceBranch } from '../engine/bindings';

export const KINDS = ['text', 'list', 'option', 'root', 'moment', 'who-knows', 'text-per-root'] as const;
export type Kind = (typeof KINDS)[number];

/** What a property holds; one Vivarium does not know is shown as text and written back as it was. */
export function kindOf(holds: string): Kind | null {
  return (KINDS as readonly string[]).includes(holds) ? (holds as Kind) : null;
}

/** A name compared without case or accents, as a property is joined to its template. */
export function sameName(left: string, right: string): boolean {
  return plainName(left) === plainName(right);
}

export function plainName(name: string): string {
  return name.normalize('NFD').replace(/\p{M}/gu, '').trim().toLocaleLowerCase('es');
}

/** The work-relative path a reference written in `from` names; null when it leaves the work. */
export function resolvePath(from: string, reference: string): string | null {
  const parts = from.split('/').slice(0, -1);
  for (const segment of reference.split('/')) {
    if (segment === '..') {
      if (!parts.pop()) return null;
    } else if (segment && segment !== '.') {
      parts.push(segment);
    }
  }
  return parts.join('/');
}

/** How `from` writes a reference to the work-relative file `to`. */
export function referenceTo(from: string, to: string): string {
  const base = from.split('/').slice(0, -1);
  const target = to.split('/');
  let shared = 0;
  while (shared < base.length && shared < target.length - 1 && base[shared] === target[shared]) shared += 1;
  const up = base.slice(shared).map(() => '..');
  const down = target.slice(shared);
  return (up.length ? [...up, ...down] : ['.', ...down]).join('/');
}

/** Where a value holds from: since always, a branch of the work, or one that is no longer there. */
export type Since =
  | { readonly kind: 'always' }
  | { readonly kind: 'branch'; readonly node: BranchNode; readonly draft: boolean; readonly rank: number }
  | { readonly kind: 'gone' };

/** `branch` is what the engine tells of it, which follows one that was moved. */
export function sinceOf(root: string, since: string | null, nodes: readonly BranchNode[], branch?: SinceBranch): Since {
  if (!since) return { kind: 'always' };
  const id = branch && !branch.gone ? branch.id : resolvePath(root, since);
  const rank = nodes.findIndex((node) => node.id === id);
  const node = nodes[rank];
  if (!node) return { kind: 'gone' };
  return { kind: 'branch', node, draft: !node.firm, rank };
}

/** The place of a value in the order it holds: since always first, a branch in the order of the work, a lost one last. */
function order(since: Since): number {
  if (since.kind === 'always') return -1;
  return since.kind === 'branch' ? since.rank : Number.MAX_SAFE_INTEGER;
}

export interface Dated<T> {
  readonly value: T;
  /** Its place in the file's list, which is how one value is taken out. */
  readonly index: number;
  readonly since: Since;
}

/** Values in the order they hold, the earliest first; of two from the same branch, the later of the file wins. */
export function inOrder<T extends { readonly since: string | null; readonly branch?: SinceBranch }>(root: string, values: readonly T[], nodes: readonly BranchNode[]): Dated<T>[] {
  return values.map((value, index) => ({ value, index, since: sinceOf(root, value.since, nodes, value.branch) }))
    .sort((left, right) => order(left.since) - order(right.since) || left.index - right.index);
}

/** The last thing said of each person or root a property speaks of (or of the property itself), newest first, each with the one before. */
export interface Latest {
  readonly now: Dated<PropertyValueView>;
  readonly before: Dated<PropertyValueView> | null;
}

export function subjectOf(value: PropertyValueView): string {
  return `${value.who ?? ''}\n${value.of ?? ''}`;
}

export function latest(root: string, property: PropertyView, nodes: readonly BranchNode[]): Latest[] {
  const found = new Map<string, Latest>();
  for (const dated of inOrder(root, property.values, nodes)) {
    const key = subjectOf(dated.value);
    found.set(key, { now: dated, before: found.get(key)?.now ?? null });
  }
  return [...found.values()];
}

/** Whether a property says anything. An empty one is not drawn, and waits in «Añadir una propiedad». */
export function filled(property: PropertyView): boolean {
  return property.values.some((value) => value.words.some((word) => word.trim() !== '') || value.who !== null);
}

/** The branches a «Desde» can name: those that hold text, the open one first and then the latest, the nearest first. */
export function branchChoices(nodes: readonly BranchNode[], open: string | null): BranchNode[] {
  const texts = nodes.filter((node) => !node.container && !node.level.holdsPlan).reverse();
  const current = texts.find((node) => node.id === open);
  return current ? [current, ...texts.filter((node) => node !== current)] : texts;
}

/** The value of a property as words, for a row, a history line or a comparison. */
export function words(value: PropertyValueView): string {
  return value.words.join(', ');
}

/** The first letter as it reads inside a sentence. */
export function lowerFirst(text: string): string {
  return text.charAt(0).toLocaleLowerCase('es') + text.slice(1);
}

export function emptyValue(fields: Partial<PropertyValueView> = {}): PropertyValueView {
  return { words: [], since: null, source: null, of: null, who: null, ...fields };
}

/** The property that says which two a relationship joins, told by what it holds: exactly two roots. */
export function joinedBy(properties: readonly PropertyView[]): PropertyView | null {
  return properties.find((property) => property.holds === 'root' && property.values.length === 1 && property.values[0]?.words.length === 2) ?? null;
}

/** A stretch of a text, and the file it links when it is a link. */
export interface Piece {
  readonly words: string;
  readonly target: string | null;
}

export function textPieces(text: string): Piece[] {
  const parts = text.split(/\[([^\]]*)\]\(([^)\s]+\.md)\)/);
  const pieces: Piece[] = [];
  for (let at = 0; at < parts.length; at += 3) {
    pieces.push({ words: parts[at] ?? '', target: null });
    if (at + 2 < parts.length) pieces.push({ words: parts[at + 1] ?? '', target: parts[at + 2] ?? '' });
  }
  return pieces.filter((piece) => piece.words !== '');
}

/** A link to a root as the author writes it on the page, «[[Name]]», and the file it names: no path is ever in sight. */
export interface TextLink {
  readonly words: string;
  readonly target: string;
}

export function hideTargets(text: string): { shown: string; links: TextLink[] } {
  const links: TextLink[] = [];
  const shown = text.replace(/\[([^\]]*)\]\(([^)\s]+\.md)\)/g, (_whole, words: string, target: string) => {
    links.push({ words, target });
    return `[[${words}]]`;
  });
  return { shown, links };
}

/** Back to the file's way, in order; what was never a link stays as she wrote it. */
export function writeTargets(shown: string, links: readonly TextLink[]): string {
  const left = [...links];
  return shown.replace(/\[\[([^\]\n]+)\]\]/g, (whole, words: string) => {
    const at = left.findIndex((one) => one.words === words);
    const found = at >= 0 ? left.splice(at, 1)[0] : links.find((one) => one.words === words);
    return found ? `[${words}](${found.target})` : whole;
  });
}
