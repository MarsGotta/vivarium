import { es } from '../../copy/es';
import type { BranchNode, NotebookEntry, NotebookSection } from '../../engine/bindings';

/** The name of a section: the kit's for a kind it adds, the interface's for the two every work has. */
export function sectionName(section: Pick<NotebookSection, 'kind' | 'label'>): string {
  const known = (es.notebook.sections as Record<string, { name: string } | undefined>)[section.kind];
  return section.label ?? known?.name ?? section.kind;
}

/** A part a revision can be about: where it sits in the work, as the navigator draws it. */
export interface PartChoice {
  readonly id: string;
  readonly label: string;
}

/** The branches that hold text, each named by where it sits. */
export function partChoices(nodes: readonly BranchNode[]): readonly PartChoice[] {
  const byId = new Map(nodes.map((node) => [node.id, node]));
  const trail = (node: BranchNode): string => {
    const parent = node.parentId ? byId.get(node.parentId) : undefined;
    return parent ? `${trail(parent)} › ${node.label}` : node.label;
  };
  return nodes.filter((node) => !node.container).map((node) => ({ id: node.id, label: trail(node) }));
}

/** The entries of a kind keep the order the engine gave them: the newest first. */
export function isDecision(entry: Pick<NotebookEntry, 'kind'>): boolean {
  return entry.kind === 'decision';
}

/** Whether Comprobar watches something for this entry, so that its page can say where it is still told. */
export function isWatched(entry: Pick<NotebookEntry, 'kind' | 'phrases'>): boolean {
  return isDecision(entry) || entry.phrases.length > 0;
}

/** The phrases of an entry after one is added: trimmed, and never twice. */
export function withPhrase(phrases: readonly string[], phrase: string): readonly string[] {
  const text = phrase.split(/\s+/).filter(Boolean).join(' ');
  if (!text || phrases.some((known) => known.toLowerCase() === text.toLowerCase())) return phrases;
  return [...phrases, text];
}

/** The phrases of an entry after one is taken away. */
export function withoutPhrase(phrases: readonly string[], phrase: string): readonly string[] {
  return phrases.filter((known) => known !== phrase);
}

/**
 * The line a closed entry shows under its title: what holds now, or the start of its text. Never what the
 * title already says, and never the provenance line an older bring-in wrote into the text.
 */
export function gistOf(entry: Pick<NotebookEntry, 'title' | 'decision' | 'text'>): string | null {
  const paragraphs = entry.text
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph && !paragraph.startsWith(es.notebook.entry.legacyOrigin));
  const line = (entry.decision ?? paragraphs.join(' ')).trim();
  const cut = entry.title.endsWith('…');
  const head = cut ? entry.title.slice(0, -1).trimEnd() : entry.title;
  if (!line.startsWith(head)) return line || null;
  const rest = line.slice(head.length).replace(/^[\s.,;:]+/, '');
  if (!rest) return null;
  return cut ? `…${rest}` : rest;
}
