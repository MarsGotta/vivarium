// A document's view read through the bridge, and the changes a view makes. It reads again when she comes back from the plain text, so a
// paragraph she edited there shows as she saved it.
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useState } from 'react';
import { ViewChange_Tags } from 'vivarium-bridge';

import { today } from '../model/clock';
import { DOCUMENT_FILES, parseView, type DocKind } from '../model/docs';
import { useRead } from './use-read';
import { useSpace } from './space-context';
import type { DocumentViewAction, DocumentViewData, GuideViewAction } from '@engine/bindings';

export type Change = 'done' | 'conflict' | 'failed';

export function useDocView(kind: DocKind, work: string) {
  const { space } = useSpace();
  const ready = space !== null && (kind === 'guide' || work !== '');
  const read = useRead<DocumentViewData>(
    space && ready
      ? () => parseView(kind === 'guide' ? space.guideView() : space.documentView(work, DOCUMENT_FILES[kind as Exclude<DocKind, 'guide'>], today()))
      : null,
    [space, work, kind],
  );
  const [problem, setProblem] = useState<Change | null>(null);
  const first = useRef(true);
  const { reload } = read;
  useFocusEffect(
    useCallback(() => {
      if (first.current) first.current = false;
      else reload();
    }, [reload]),
  );
  /** Makes one change of the view over the revision it was read from, and reads the view again. */
  const act = useCallback(
    (action: DocumentViewAction | GuideViewAction): Change => {
      const data = read.value;
      if (!space || !data) return 'failed';
      let result: Change = 'failed';
      try {
        const outcome =
          kind === 'guide'
            ? space.guideViewAction(data.revision, JSON.stringify(action), today())
            : space.documentViewAction(work, DOCUMENT_FILES[kind as Exclude<DocKind, 'guide'>], data.revision, JSON.stringify(action), today());
        result = outcome.tag === ViewChange_Tags.Done ? 'done' : outcome.tag === ViewChange_Tags.Conflict ? 'conflict' : 'failed';
      } catch {
        result = 'failed';
      }
      setProblem(result === 'done' ? null : result);
      reload();
      return result;
    },
    [space, read.value, kind, work, reload],
  );
  return { data: read.value, failed: read.failed, reload, act, problem, space };
}
