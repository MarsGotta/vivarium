import type { PropertyView, RootType } from '../../../engine/bindings';
import type { Engine } from '../../../engine/engine.service';
import { momentReads, seasonsOf, type Seasons } from '../../../rules/story/seasons';

export interface MonthsData {
  readonly seasons: Seasons;
  readonly types: readonly RootType[];
  readonly properties: ReadonlyMap<string, readonly PropertyView[]>;
}

/** Reads what the roots of a work say of the months, as the phone does. */
export async function readMonths(engine: Engine, work: string): Promise<MonthsData> {
  const [catalogue, templates, moments] = await Promise.all([engine.listRoots(work), engine.templates(work), engine.rootMoments(work)]);
  const seasons = seasonsOf({ catalogue, templates, ...momentReads(moments) });
  return { seasons, types: catalogue.types, properties: new Map(moments.roots.map((root) => [root.id, root.properties])) };
}
