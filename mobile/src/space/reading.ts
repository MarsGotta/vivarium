// Reads everything the first screens show from a space, through the bridge's three reads. Nothing is written.
import {
  authorOf,
  parseResume,
  parseStatus,
  parseWork,
  worksOf,
  type Resume,
  type SpaceReads,
  type SpaceStatus,
  type WorkSummary,
  type WorkView,
} from '../platform/payload';

export interface Reading {
  readonly status: SpaceStatus;
  readonly works: readonly WorkSummary[];
  readonly views: Readonly<Record<string, WorkView | undefined>>;
  readonly resumes: Readonly<Record<string, Resume | undefined>>;
  readonly author: string;
}

/** What each work said when it was last read; null for one that has changed since. */
export type Kept = Map<string, { readonly view: WorkView; readonly resume: Resume } | null>;

/** Forgets what the works named here said. A change that names none may have been in any of them. */
export function changed(kept: Kept, names: readonly unknown[]): void {
  const works = [...kept.keys()];
  const named = works.filter((work) => names.includes(work));
  for (const work of named.length > 0 ? named : works) kept.set(work, null);
}

/** Reads everything the first screens show, once, from a space; a work in `kept` that has not changed is not asked again. Nothing is
 * written. */
export function readSpace(space: SpaceReads, kept: Kept = new Map()): Reading {
  const status = parseStatus(space.spaceStatus());
  const works = worksOf(status);
  const views: Record<string, WorkView> = {};
  const resumes: Record<string, Resume> = {};
  for (const { id } of works) {
    const said = kept.get(id) ?? { view: parseWork(space.workTree(id)), resume: parseResume(space.resume(id)) };
    kept.set(id, said);
    views[id] = said.view;
    resumes[id] = said.resume;
  }
  return { status, works, views, resumes, author: authorOf(status) };
}
