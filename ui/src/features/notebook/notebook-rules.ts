import { es, fill } from '../../copy/es';
import { markdownLine } from '../../rules/markdown';
import { type Standing, type WorkPlaces, pendingWhere, placesAffected } from '../../rules/notebook';
import { type TitledText, description, isCutTitle, partName, partList, partsNamed, titleFromText, withoutEllipsis, withoutYear } from '../../rules/notebook-lines';
import { shortDay } from '../../rules/planned';
import type { BranchNode, NotebookEntry, NotebookSection, RetiredPlace } from '../../engine/bindings';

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

/** Whether Revisar watches something for this entry, so that its page can say where it is still told. */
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

/** What an entry says, as plain words on one line: what holds now, or its text, without the provenance line an older bring-in wrote into it. */
export function wholeLine(entry: Pick<NotebookEntry, 'decision' | 'text'>): string {
  const paragraphs = entry.text
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph && !paragraph.startsWith(es.notebook.entry.legacyOrigin));
  return markdownLine((entry.decision ?? paragraphs.join(' ')).trim());
}

/**
 * The title of a closed entry and what its text says after it (PropCuaderno). The author's own title stays as she wrote
 * it, without the years of its days; a title an older bring-in cut from the text with «…» becomes a short title taken
 * from that text. The text goes on after the title only where it starts with it, so the title is never said twice.
 */
function titled(entry: Pick<NotebookEntry, 'title' | 'decision' | 'text'>): TitledText {
  const title = markdownLine(entry.title);
  const line = wholeLine(entry);
  if (isCutTitle(title)) {
    const head = withoutEllipsis(title);
    return line.startsWith(head) ? titleFromText(line) : { title: titleFromText(head).title, rest: line };
  }
  return { title: withoutYear(title), rest: line.startsWith(title) ? line.slice(title.length) : line };
}

/** The short bold title of a closed entry. */
export function titleOf(entry: Pick<NotebookEntry, 'title' | 'decision' | 'text'>): string {
  return titled(entry).title;
}

/** The description of a closed entry under its title: one or two lines that do not start with the title, never the provenance line. */
export function gistOf(entry: Pick<NotebookEntry, 'title' | 'decision' | 'text'>): string | null {
  return description(titled(entry).rest);
}

/** The most parts a meta line names, so that it stays on one line. */
const MOST_PARTS = 4;

/**
 * The parts an entry affects, as its meta line lists them («8 (III), 9 (I) y 9 (II)»): the places that still tell what it
 * replaced, the part it is about, and the parts its own words name that the work has. None when nothing says so.
 */
export function partsOf(entry: Pick<NotebookEntry, 'title' | 'decision' | 'text' | 'about' | 'aboutName'>, places: readonly RetiredPlace[], work: WorkPlaces): string {
  const about = entry.about ? work.nodes.find((node) => node.id === entry.about) : undefined;
  const aboutName = about ? partName(about, work.nodes) : entry.aboutName;
  const names = [...placesAffected(places, work), ...(aboutName ? [aboutName] : []), ...partsNamed(`${entry.title} ${wholeLine(entry)}`, work.nodes)];
  return partList([...new Set(names)].slice(0, MOST_PARTS));
}

/**
 * What a decision says in its row and in its detail (P16), on the Mac and on the phone. `places` are where the old version is
 * still told, so none unless it waits for the text.
 */
export function decisionFace(entry: NotebookEntry, standing: Standing, places: readonly RetiredPlace[], work: WorkPlaces) {
  const touched = partsOf(entry, places, work);
  const affects = touched ? fill(es.notebook.standing.affects, { parts: touched }) : es.notebook.pages.nowhere;
  return {
    title: titleOf(entry),
    meta: [entry.date ? shortDay(entry.date) : null, affects].filter(Boolean).join(' · '),
    said: gistOf(entry) ?? (standing === 'decided' && !touched ? es.notebook.pages.heeded : ''),
    still: places.length ? fill(es.notebook.pages.still, { where: pendingWhere(places, work) }) : null,
  };
}
