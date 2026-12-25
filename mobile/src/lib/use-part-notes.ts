// The outline's sentence about each part, read once for the page that shows it. A work with no outline has none.
import type { DocumentViewData } from '@engine/bindings';

import { today } from '../model/clock';
import { outlineOf, partNotes } from '../model/metrics';
import { useRead } from './use-read';
import { useWork } from './use-work';

const NONE: ReadonlyMap<string, string> = new Map();

export function usePartNotes(): ReadonlyMap<string, string> {
  const { space, work, view } = useWork();
  const document = view ? outlineOf(view) : null;
  const read = useRead<ReadonlyMap<string, string>>(
    space && work && document
      ? () => partNotes(JSON.parse(space.documentView(work.id, document, today())) as DocumentViewData)
      : null,
    [space, work?.id, document],
  );
  return read.value ?? NONE;
}
