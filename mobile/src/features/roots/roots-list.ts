// Raíces: the list of the roots of the open work, as the Mac's navigator groups them, drawn by the iPhone's tab and the iPad's sidebar.
import type { RootCatalogue, RootSummary } from '@engine/bindings';
import { openByDefault, rootGroups } from '@ui/rules/roots/roots';
import { fill } from '@ui/copy/es';

import { roots as words } from '../../copy/copy';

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
  /** All of them, and then as the Mac groups them: those in no group, and each group, also one with nothing in it yet. */
  readonly roots: readonly RootLine[];
  readonly loose: readonly RootLine[];
  readonly groups: readonly { readonly id: string; readonly name: string; readonly roots: readonly RootLine[] }[];
  /** Opened in the sidebar the first time: the people and the ties between them. */
  readonly open: boolean;
}

export interface ViewRow {
  readonly id: 'map';
  readonly label: string;
  readonly icon: string;
  readonly meta: string | null;
}

export interface RootsListModel {
  readonly views: readonly ViewRow[];
  readonly types: readonly TypeRow[];
}

export function rootsList(catalogue: RootCatalogue, query = ''): RootsListModel {
  const rows = rootGroups(catalogue, query, words.other, null);
  const icons = new Map(catalogue.types.map((type) => [type.id, type.icon]));
  const opened = openByDefault(rows);
  const types = rows.map<TypeRow>((row) => {
    const line = (root: RootSummary): RootLine => ({ id: root.id, name: root.name, icon: icons.get(root.typeId) ?? row.icon });
    const own = [...row.roots, ...row.groups.flatMap((group) => group.roots)];
    return {
      id: row.id,
      label: row.label,
      icon: BOARD_ICONS[row.id] ?? row.icon,
      count: own.length,
      roots: own.map(line),
      loose: row.roots.map(line),
      groups: row.groups.map((group) => ({ id: group.id, name: group.name, roots: group.roots.map(line) })),
      open: opened.has(row.id),
    };
  });
  const searching = query.trim() !== '';
  return {
    // The map alone: the other views stand in the Árbol, under «Vistas».
    views: searching ? [] : [{ id: 'map', label: words.mapTitle, icon: 'waypoints', meta: null }],
    types,
  };
}

/** The type of a root, by the kit: its plural names the screen that leads back to the list. */
export function typePlural(catalogue: RootCatalogue, root: RootSummary): string {
  return catalogue.types.find((type) => type.id === root.typeId)?.plural ?? words.other;
}

/** «1 escena en común» / «14 escenas juntas». */
export function scenesTogether(count: number): string {
  return fill(count === 1 ? words.card.scenesTogether.one : words.card.scenesTogether.many, { count: String(count) });
}
