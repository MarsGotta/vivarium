import type { PropertyView, RootType, Understanding } from '../../engine/bindings';
import type { Engine } from '../../engine/engine.service';
import { seasonsOf, type Seasons } from '../../rules/seasons';

export interface MonthsData {
  readonly seasons: Seasons;
  readonly types: readonly RootType[];
  readonly properties: ReadonlyMap<string, readonly PropertyView[]>;
}

async function understood(engine: Engine, work: string, all: readonly (readonly PropertyView[])[]): Promise<ReadonlyMap<string, Understanding | null>> {
  const words = new Set(all.flat().filter((one) => one.holds === 'moment').flatMap((one) => one.values.at(-1)?.words[0]?.trim() || []));
  return new Map(await Promise.all([...words].map(async (one) => [one, await engine.understandMoment(work, one)] as const)));
}

/** Reads what the roots of a work say of the months, as the phone does, asking the engine to understand each moment once. */
export async function readMonths(engine: Engine, work: string): Promise<MonthsData> {
  const [catalogue, templates] = await Promise.all([engine.listRoots(work), engine.templates(work)]);
  const properties = new Map(await Promise.all(catalogue.roots.map(async (root) => {
    // A root that cannot be read has nothing to say here; Salud tells what is wrong with it.
    const read = await engine.rootProperties(work, root.id).catch(() => null);
    return [root.id, read?.properties ?? []] as const;
  })));
  const said = await understood(engine, work, [...properties.values()]);
  const seasons = seasonsOf({
    catalogue,
    templates,
    properties: (root) => properties.get(root) ?? [],
    understand: (words) => said.get(words) ?? null,
  });
  return { seasons, types: catalogue.types, properties };
}
