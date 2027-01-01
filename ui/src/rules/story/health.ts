// Plain TypeScript, no framework: Salud as the author reads it, the same in the status bar's popover and in Ajustes › Modelos y
// salud. One item per problem, each said in plain words that end with a period: no paths, no file names, no internal words.
import { es, fill } from '../../copy/es';
import type { HealthFinding } from '../../engine/bindings';

const copy = es.health;

/** «Charlotte Atkinson y Lucinda Atkinson»: names in a list; past four, the first three and how many more. */
function nameList(names: readonly string[]): string {
  if (names.length > 4) return `${names.slice(0, 3).join(', ')} y ${names.length - 3} más`;
  return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} y ${names.at(-1)}`;
}

/** «Aida Barnes y de Casa de los Barnes»: the roots an alias is in, each with its «de» after the first. */
function rootList(roots: readonly string[]): string {
  if (roots.length < 2) return roots.join('');
  return `${roots.slice(0, -1).join(', de ')} y de ${roots.at(-1)}`;
}

/** A file's name said in words, for a root whose header cannot be read: «aida-barnes.md» → «aida barnes». */
function nameInWords(path: string): string {
  const file = path.split('/').filter(Boolean).at(-1) ?? path;
  return file.replace(/\.md$/i, '').replace(/[-_]+/g, ' ').trim();
}

/** The document a missing file of the work is, in words: «la Escaleta», never «outline.md». */
function documentName(path: string): string {
  return (copy.documents as Readonly<Record<string, string>>)[path] ?? copy.documents.other;
}

/** What a file with links that lead nowhere is called: a document of the work by its name in Vivarium, anything else by the
 *  title the engine read from it. */
function placeTitle(finding: Finding<'linksNowhere'>): string {
  const documents = copy.documentTitles as Readonly<Record<string, string>>;
  return (finding.place === 'document' ? documents[finding.id] : undefined) ?? finding.title;
}

/** «"X" enlaza a un archivo que ya no existe.», or to how many when they are several. */
function brokenLinks(name: string, links: number): string {
  return fill(links > 1 ? copy.plain.brokenLinks : copy.plain.brokenLink, { name, count: String(links) });
}

/** «3 notas del archivo son grupos o motivos. ¿Traerlas a Raíces?»: only the notes that can move are counted. */
function archivedLine(archived: Finding<'archivedRoots'>['archived']): string {
  const movable = archived.notes.filter((note) => !note.taken);
  const [first] = movable;
  if (movable.length === 1 && first) return fill(copy.plain.archivedRootsOne, { kind: first.kind });
  const kinds = archived.kinds.length > 1 ? `${archived.kinds.slice(0, -1).join(', ')}${copy.archived.or}${archived.kinds.at(-1)}` : archived.kinds.join('');
  return fill(copy.plain.archivedRoots, { count: String(movable.length), kinds });
}

type Finding<K extends HealthFinding['kind']> = Extract<HealthFinding, { kind: K }>;

/** How each kind of finding is said: `work` is the tree it is about, `links` how many files a root's broken links point to. */
const SAY: { readonly [K in HealthFinding['kind']]: (finding: Finding<K>, work: string, links: number) => string } = {
  missingFile: (finding) => fill(copy.plain.missingFile, { document: documentName(finding.path) }),
  missingCover: (finding) => fill(copy.plain.missingCover, { name: finding.title }),
  oldKeys: (finding) => fill(copy.plain.oldKeys, { name: finding.rootName, keys: finding.keys.join(', ') }),
  malformedRoot: (finding) => fill(copy.plain.malformedRoot, { name: nameInWords(finding.path) }),
  unreadable: (finding) => fill(copy.plain.unreadable, { name: finding.place === 'document' ? documentName(finding.id) : `«${finding.title}»` }),
  brokenLink: (finding, _work, links) => brokenLinks(finding.rootName, links),
  repeatedAlias: (finding) => fill(copy.plain.repeatedAlias, { alias: finding.alias, roots: rootList(finding.roots) }),
  aliasInName: (finding) => fill(copy.plain.aliasInName, { alias: finding.alias, root: finding.root, names: nameList(finding.names) }),
  ignoredType: (finding) => fill(copy.plain.ignoredType, { id: finding.id }),
  linksNowhere: (finding) =>
    fill(finding.links > 1 ? copy.plain.linksNowhere : copy.plain.linkNowhere, { title: placeTitle(finding), count: String(finding.links) }),
  versionsRefused: () => copy.plain.versionsRefused,
  archivedRoots: (finding) => archivedLine(finding.archived),
  indexStale: (_finding, work) => fill(copy.plain.indexStale, { work }),
  connectionDown: (finding) => `${connectionTitle(finding)}.`,
  dictationModelPartial: () => `${copy.rows.dictationPartial}.`,
};

/** What a health check found, in the words of Salud. `links` is how many files a root's broken links point to; `work` is
 *  the tree the finding is about. */
export function plainFinding(finding: HealthFinding, work: string, links = 1): string {
  const say = SAY[finding.kind] as (finding: HealthFinding, work: string, links: number) => string;
  return say(finding, work, links);
}

function connectionTitle(finding: Finding<'connectionDown'>): string {
  const names = copy.rows.connectionDown[finding.service] as Readonly<Record<string, string>>;
  return names[finding.problem] ?? copy.rows.connections;
}

/** The heading of an item in Ajustes, where the space's trees are listed together: what it is, and in which tree. */
export function itemTitle(finding: HealthFinding, work: string | null): string {
  const titles = copy.titles;
  const where = (title: string): string => (work === null ? fill(titles.inSpace, { title }) : fill(titles.inWork, { title, work }));
  switch (finding.kind) {
    case 'connectionDown':
      return connectionTitle(finding);
    case 'dictationModelPartial':
      return copy.rows.dictationPartial;
    case 'indexStale':
      return fill(titles.indexStale, { work: work ?? '' });
    default:
      return where(titles[finding.kind]);
  }
}

/** One item of Salud: its heading for Ajustes, what it says, and the finding its button acts on. A group (the files of a tree
 *  whose links lead nowhere) holds its items, which unfold under it. */
export interface HealthItem {
  readonly key: string;
  readonly title: string;
  readonly text: string;
  readonly finding: HealthFinding;
  readonly members?: readonly HealthItem[];
  /** The links of a root that lead nowhere and sit where the author can edit them: the ones «Arreglar» can point at another root. */
  readonly repairable?: readonly string[];
}

/** Where a finding belongs: every broken link of one root is one problem, the rest is one each. */
function itemKey(finding: HealthFinding): string {
  return finding.kind === 'brokenLink' ? `brokenLink:${finding.rootId}` : JSON.stringify(finding);
}

/**
 * The items of Salud for one tree (or for the space, when `work` is null), one per distinct problem: the same warning found
 * twice is said once, and a root whose links lead to several missing files is one item that says how many. The popover and
 * Ajustes are both made from this, so they say the same.
 */
export function healthItems(findings: readonly HealthFinding[], work: string | null): HealthItem[] {
  const items = new Map<string, { finding: HealthFinding; targets: Set<string>; editable: Set<string> }>();
  for (const finding of findings) {
    const key = itemKey(finding);
    const item = items.get(key) ?? { finding, targets: new Set<string>(), editable: new Set<string>() };
    if (finding.kind === 'brokenLink') {
      item.targets.add(finding.target);
      if (finding.editable) item.editable.add(finding.target);
    }
    items.set(key, item);
  }
  const all: HealthItem[] = [...items].map(([key, { finding, targets, editable }]) => ({
    key,
    title: itemTitle(finding, work),
    text: plainFinding(finding, work ?? '', targets.size),
    finding,
    ...(editable.size ? { repairable: [...editable] } : {}),
  }));
  return grouped(all, work);
}

/** The kinds whose items are one group when they are several: the key of their titles and their line. */
const GROUPS: readonly { readonly kind: HealthFinding['kind']; readonly title: 'linksGroup' | 'repeatedAliasGroup' | 'aliasInNameGroup'; readonly text: 'linksGroup' | 'repeatedAliasGroup' | 'aliasInNameGroup' }[] = [
  { kind: 'linksNowhere', title: 'linksGroup', text: 'linksGroup' },
  { kind: 'repeatedAlias', title: 'repeatedAliasGroup', text: 'repeatedAliasGroup' },
  { kind: 'aliasInName', title: 'aliasInNameGroup', text: 'aliasInNameGroup' },
];

/** The items of one kind as one when they are several («9 textos tienen enlaces…», «3 alias están en más de una raíz.»), which
 *  unfolds into the list. */
function grouped(items: readonly HealthItem[], work: string | null): HealthItem[] {
  return GROUPS.reduce((rest, { kind, title, text }) => {
    const members = rest.filter((item) => item.finding.kind === kind);
    const [first] = members;
    if (members.length < 2 || !first) return rest;
    const group: HealthItem = {
      key: `${kind}:${work ?? ''}`,
      title: work === null ? fill(copy.titles.inSpace, { title: copy.titles[title] }) : fill(copy.titles.inWork, { title: copy.titles[title], work }),
      text: fill(copy.plain[text], { count: String(members.length) }),
      finding: first.finding,
      members,
    };
    const at = rest.indexOf(first);
    return [...rest.slice(0, at), group, ...rest.slice(at).filter((item) => item.finding.kind !== kind)];
  }, [...items]);
}
