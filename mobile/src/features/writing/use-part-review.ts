// The review of the part on screen: comments, the checks without a model, the names of the roots, spelling, publishing, its header
// image, and what the Mac's team does with it (chat, draft, second reading). Each reads and changes the part through the engine over
// the revision she saved, and all of it is about one work and part.
import { useCallback, useMemo, useRef } from 'react';

import type { ReviewPorts } from '../../editor/part-ports';
import { useOutputs } from '../publishing/use-outputs';
import { opensCycle } from '../review/close-model';
import { useReading } from '../review/use-reading';
import { useComments, useMentions, useNow, usePublish } from '../review/use-review';
import { useSecondReading } from '../review/use-second-reading';
import { useAi } from '../team/ai-context';
import { useChat } from '../team/use-chat';
import { useCover } from './use-cover';
import { useDraft } from './use-draft';
import type { PartOnScreen } from './use-part-on-screen';
import type { PartPanels } from './use-part-panels';
import { useSpelling } from './use-spelling';
import { useTwoVersions } from './use-two-versions';

/** What the Mac's team does with the part: the chat, the draft and the second reading. */
function useTeamReview({ view, part, node, handle }: PartOnScreen, ports: ReviewPorts, comments: () => Promise<void>, close: () => void) {
  const chat = useChat(ports);
  const drafting = useDraft(ports);
  const secondPart = part && {
    named: { label: part.label, level: node?.level ?? { noun: '', gender: part.gender } },
    draft: part.status === 'draft',
    reopened: part.reopened,
  };
  // A text of a work that comes out together closes its cycle when it is approved (E154).
  const together = view?.installments === false;
  const { standing } = useAi();
  const second = useSecondReading(ports, secondPart, comments, opensCycle(together, standing) ? close : undefined);
  // A draft she accepts is read by the other model, when the setting asks for it.
  const draft = {
    ...drafting,
    accept: async (id: string) => {
      const out = await drafting.accept(id);
      if (!out) void second.afterDraft();
      return out;
    },
  };
  /** Where a draft goes: the caret, or, with none, the top of the part, as the Mac needs a place for it. */
  const placement = useCallback(async () => {
    const where = await handle.current?.ask({ kind: 'draftCursor' });
    const first = part?.blocks[0];
    return (where?.kind === 'draftCursor' ? where.cursor : null) ?? (first ? { blockId: first.id, offset: 0 } : null);
  }, [handle, part]);
  return { chat, draft, second, together, standing, placement };
}

export function usePartReview(screen: PartOnScreen, { panel, setClosing }: PartPanels, wide: boolean) {
  const { space, reading, view, work, partId, part, handle, session } = screen;
  const { saver, reread } = session;
  const twoVersions = useTwoVersions({ work, part: partId, saver, reread });
  const spelling = useSpelling({ space, work, part: partId, editor: handle });
  const marked = useRef<readonly string[]>([]);
  marked.current = spelling.words;
  const readings = view?.readings;
  const ports = useMemo<ReviewPorts>(() => ({ space, work, part: partId, editor: handle, saver, reread, flagged: () => marked.current, readings }), [space, work, partId, handle, saver, reread, readings]);
  const comments = useComments(ports);
  const now = useNow(ports);
  const readingRuns = useReading(ports, panel === 'review' || panel === 'publish', comments.load);
  const publish = usePublish(ports);
  const mentions = useMentions(ports);
  const cover = useCover(ports, part, reading, wide ? 'iPad' : 'iPhone');
  const outputs = useOutputs(ports);
  const team = useTeamReview(screen, ports, comments.load, () => setClosing(true));
  return { ...team, twoVersions, spelling, ports, readings, comments, now, readingRuns, publish, mentions, cover, outputs };
}

export type PartReview = ReturnType<typeof usePartReview>;
