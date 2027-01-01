// The outline's sentence about each part, read once for the page that shows it. A work with no outline has none.
import type { DocumentViewData } from '@engine/bindings';

import { outlineOf, partNotes } from './metrics-model';
import { useRead } from '../../../space/use-read';
import { useWork } from '../../../space/use-work';

const NONE: ReadonlyMap<string, string> = new Map();

export function usePartNotes(): ReadonlyMap<string, string> {
  const { space, work, view } = useWork();
  const document = view ? outlineOf(view) : null;
  const workId = work?.id;
  const read = useRead<ReadonlyMap<string, string>>(
    () => (space && workId !== undefined && document ? partNotes(JSON.parse(space.documentView(workId, document)) as DocumentViewData) : undefined),
    [space, workId, document],
  );
  return read.value ?? NONE;
}
