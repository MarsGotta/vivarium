// Raíces: the list of the roots of the open work, as the Mac's navigator groups them, drawn by the iPhone's tab and the iPad's sidebar.
import type { CanonDocument, RootCatalogue, RootSummary, WorkDocument, WorkView } from '@engine/bindings';
import { openByDefault, rootGroups } from '@ui/rules/roots';
import { fill } from '@ui/copy/es';

import { roots as words } from './copy';

/** The glyph each kind of root takes on the boards of the phone, where they differ from the kit's own. */
const BOARD_ICONS: Readonly<Record<string, string>> = {
  Character: 'user',
  Relationship: 'link',
  Place: 'map-pin',
  Object: 'package',
  Secret: 'lock',
  'navigator:Hilos y arcos': 'git-branch',
};

export interface RootLine {
  readonly id: string;
  readonly name: string;
  readonly icon: string;
}

export interface TypeRow {
  readonly id: string;
  readonly label: string;
  readonly icon: string;
  readonly count: number;
  readonly roots: readonly RootLine[];
  /** Opened in the sidebar the first time: the people and the ties between them. */
  readonly open: boolean;
}

export interface ViewRow {
  readonly id: 'map' | 'chronology' | 'knows' | 'canon';
  readonly label: string;
  readonly icon: string;
  readonly meta: string | null;
  /** Drawn as the board draws it; the screen it opens comes in a later wave. */
  readonly inert: boolean;
}

export interface WorkDocRow {
  readonly id: string;
  /** Which document it is: its page opens from this, with Raíces as the way back. */
  readonly kind: 'zeed' | 'tone';
  readonly name: string;
  readonly icon: string;
}

export interface RootsListModel {
  readonly docs: readonly WorkDocRow[];
  readonly views: readonly ViewRow[];
  readonly types: readonly TypeRow[];
}

/** «8 episodios» for a canon that is transcripts of a series, «3 documentos» for any other. */
export function canonCount(documents: readonly CanonDocument[]): string | null {
  if (documents.length === 0) return null;
  const coded = documents.every((document) => /^\s*[ts]\d{1,2}\s*[ex]\d{1,3}\s*$/iu.test(document.title));
  const noun = coded ? ['episodio', 'episodios'] : ['documento', 'documentos'];
  return `${documents.length} ${documents.length === 1 ? noun[0] : noun[1]}`;
}

function docsOf(view: WorkView | undefined): WorkDocRow[] {
  const own: Readonly<Record<string, { name: string; icon: string }>> = {
    zeed: { name: 'Semilla', icon: 'sprout' },
    tone: { name: 'Tono', icon: 'audio-lines' },
  };
  return (view?.documents ?? []).flatMap((document: WorkDocument) => {
    const kind = own[document.kind];
    return kind ? [{ id: document.id, kind: document.kind as 'zeed' | 'tone', name: document.name ?? kind.name, icon: kind.icon }] : [];
  });
}

export function rootsList(catalogue: RootCatalogue, view: WorkView | undefined, canon: readonly CanonDocument[], query = ''): RootsListModel {
  const rows = rootGroups(catalogue, query, words.other, null);
  const icons = new Map(catalogue.types.map((type) => [type.id, type.icon]));
  const opened = openByDefault(rows);
  const types = rows.map<TypeRow>((row) => {
    const own = [...row.roots, ...row.groups.flatMap((group) => group.roots)];
    return {
      id: row.id,
      label: row.label,
      icon: BOARD_ICONS[row.id] ?? row.icon,
      count: own.length,
      roots: own.map((root: RootSummary) => ({ id: root.id, name: root.name, icon: icons.get(root.typeId) ?? row.icon })),
      open: opened.has(row.id),
    };
  });
  const searching = query.trim() !== '';
  return {
    docs: searching ? [] : docsOf(view),
    views: searching
      ? []
      : [
          { id: 'map', label: words.mapTitle, icon: 'waypoints', meta: null, inert: false },
          ...(view?.storyTime ? [{ id: 'chronology' as const, label: words.chronologyTitle, icon: 'calendar-range', meta: null, inert: false }] : []),
          { id: 'knows', label: words.knows, icon: 'key-round', meta: null, inert: true },
          { id: 'canon', label: words.canonTitle, icon: 'tv', meta: canonCount(canon), inert: false },
        ],
    types,
  };
}

/** The type of a root, by the kit: its plural names the screen that leads back to the list. */
export function typePlural(catalogue: RootCatalogue, root: RootSummary): string {
  return catalogue.types.find((type) => type.id === root.typeId)?.plural ?? words.other;
}

/** «1 escena juntas» / «14 escenas juntas». */
export function scenesTogether(count: number): string {
  return fill(count === 1 ? words.card.scenesTogether.one : words.card.scenesTogether.many, { count: String(count) });
}

/** The route of one of the work's documents opened from Raíces: `from=raices` makes the way back in its bar say «Raíces». */
export function documentRoute(workId: string, kind: 'zeed' | 'tone'): { pathname: '/documento'; params: { doc: string; work: string; from: 'raices' } } {
  return { pathname: '/documento', params: { doc: kind, work: workId, from: 'raices' } };
}
