// What the bridge sends: the desktop's own payloads, as JSON. The types are the desktop's generated bindings, imported
// as types only, so the two apps cannot drift apart.
import type { Resume, SpaceStatus, WorkSummary, WorkView } from '@engine/bindings';

export type { BranchNode, Followed, NodeStatus, Resume, SpaceStatus, TypeInfo, WorkSummary, WorkView } from '@engine/bindings';

/** What the screens read of the bridge's `Space`: the three payloads, as JSON text. */
export interface SpaceReads {
  spaceStatus(): string;
  workTree(workId: string): string;
  resume(workId: string): string;
}

export function parseStatus(json: string): SpaceStatus {
  return JSON.parse(json) as SpaceStatus;
}

export function parseWork(json: string): WorkView {
  return JSON.parse(json) as WorkView;
}

export function parseResume(json: string): Resume {
  return JSON.parse(json) as Resume;
}

/** The works of a status the library lists: those whose folder is there. */
export function worksOf(status: SpaceStatus): WorkSummary[] {
  return status.kind === 'space' ? status.works.filter((work) => !work.missing) : [];
}

/** The name of the author space: the folder's name, as the Mac's sidebar footer shows it. */
export function authorOf(status: SpaceStatus): string {
  return status.kind === 'space' ? status.folder : '';
}
