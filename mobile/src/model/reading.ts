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
} from './payload';

export interface Reading {
  readonly status: SpaceStatus;
  readonly works: readonly WorkSummary[];
  readonly views: Readonly<Record<string, WorkView | undefined>>;
  readonly resumes: Readonly<Record<string, Resume | undefined>>;
  readonly author: string;
}

/** Reads everything the first screens show, once, from a space. Nothing is written. */
export function readSpace(space: SpaceReads): Reading {
  const status = parseStatus(space.spaceStatus());
  const works = worksOf(status);
  const views: Record<string, WorkView> = {};
  const resumes: Record<string, Resume> = {};
  for (const work of works) {
    views[work.id] = parseWork(space.workTree(work.id));
    resumes[work.id] = parseResume(space.resume(work.id));
  }
  return { status, works, views, resumes, author: authorOf(status) };
}
