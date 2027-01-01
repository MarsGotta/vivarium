// The root on the page as React reads it: its session, what its template and the work say, and the lines the page draws.
import { useEffect, useMemo, useSyncExternalStore } from 'react';

import type { BranchNode, RootCatalogue, RootSummary, TemplateView, UsedProperty } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { missingOf, othersOf, rowsOf, shortNameOf, shownProperty, type RootRow } from '@ui/rules/roots/root-page';

import { useSpace } from '../../../space/space-context';
import { useEngine } from '../../../space/use-fresh';
import { attempt, readCatalogue, readRoot, type RootsReads } from '../../../space/roots-reads';
import { readTemplates, readUsed, type PagesSpace } from './bridge';
import { RootSession, type Snapshot } from './session';

export interface OpenRoot {
  readonly session: RootSession;
  readonly state: Snapshot;
  readonly work: string;
  readonly root: string;
  readonly name: string;
  /** What the page calls it in a sentence (`shortNameOf`). */
  readonly shortName: string;
  readonly aliases: readonly string[];
  readonly status: string | null;
  readonly catalogue: RootCatalogue;
  readonly roots: readonly RootSummary[];
  readonly nodes: readonly BranchNode[];
  readonly templates: readonly TemplateView[];
  readonly template: TemplateView | null;
  readonly used: readonly UsedProperty[];
  readonly rows: readonly RootRow[];
  readonly missing: ReturnType<typeof missingOf>;
  readonly others: UsedProperty[];
}

/** The space as the pages of the roots read and write it. */
export function usePagesSpace(): (PagesSpace & RootsReads) | null {
  return useSpace().space;
}

/** What the work says around the root, read again when the space is. */
function useAround(space: (PagesSpace & RootsReads) | null, work: string, root: string, revision: string | undefined) {
  return useEngine(() => {
    if (!space) return null;
    const catalogue = attempt(() => readCatalogue(space, work));
    const view = attempt(() => readRoot(space, work, root));
    if (!catalogue || !view) return null;
    return { catalogue, view, templates: attempt(() => readTemplates(space, work)) ?? [], used: attempt(() => readUsed(space, work)) ?? [] };
  }, [space, work, root], [revision]);
}

function useSession(space: PagesSpace | null, work: string, root: string): RootSession | null {
  const { reading } = useSpace();
  const session = useMemo(() => (space ? attempt(() => new RootSession(space, work, root)) : null), [space, work, root]);
  useEffect(() => session?.refresh(), [session, reading]);
  return session;
}

const nothing = () => () => undefined;
const none = () => null;

/** The rows of the page and what may still be added to it. */
function proposals(state: Snapshot, template: TemplateView | null, used: readonly UsedProperty[]) {
  const proposed = template?.properties ?? [];
  const awaited = state.fresh ? proposed.filter((one) => one.shownAtCreation).map((one) => one.name) : [];
  const rows = rowsOf(state.data.properties, proposed, (property) => shownProperty(property, state.opened, state.fresh), awaited);
  return { rows, missing: missingOf(proposed, rows), others: othersOf(used, rows, proposed) };
}

export function useRoot(work: string, root: string): OpenRoot | null {
  const space = usePagesSpace();
  const { reading } = useSpace();
  const session = useSession(space, work, root);
  const state = useSyncExternalStore<Snapshot | null>(session?.subscribe ?? nothing, session?.snapshot ?? none);
  const around = useAround(space, work, root, state?.data.revision);
  if (!session || !state || !around) return null;
  const { catalogue, view, templates, used } = around;
  const template = templates.find((one) => one.id === view.summary.typeId) ?? null;
  return {
    session,
    state,
    work,
    root,
    name: view.summary.name,
    shortName: shortNameOf(view.summary.name, view.summary.aliases),
    aliases: view.summary.aliases,
    status: view.status,
    catalogue,
    roots: catalogue.roots,
    nodes: reading?.views[work]?.nodes ?? [],
    templates,
    template,
    used,
    ...proposals(state, template, used),
  };
}

/** What a template is called; the blank one and one the work lacks say so. */
export function templateTitle(open: Pick<OpenRoot, 'template' | 'state'>): string {
  if (open.state.data.unknownTemplate) return es.rootPage.properties.unknownTemplate;
  return open.template?.title ?? es.rootPage.properties.blank;
}
