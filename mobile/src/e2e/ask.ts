// The screenshots' and journeys' way to use the chat without a finger: a launch can ask the Mac's team something, apply the first
// proposal of the answer, or ask for a draft. It exists only in a build made with `EXPO_PUBLIC_E2E=1`; a normal build holds none of it.
import { useEffect, useEffectEvent, useRef } from 'react';

import { proposalView } from '../features/team/ai';
import { useAi } from '../features/team/ai-context';
import { note } from './note';
import type { DraftCursor } from '@engine/bindings';
import type { ChatController } from '../features/team/use-chat';
import type { DraftController } from '../features/writing/use-draft';

export interface LaunchAsks {
  /** A chat message to send once the part is open. */
  readonly ask?: string;
  /** Applies the first open proposal of the conversation, once the answer is whole. */
  readonly apply?: boolean;
  /** A direction for a draft to ask for. */
  readonly draft?: string;
}

/** What this process already asked: a launch's screen may be mounted twice, and the Mac is asked once. */
const already = new Set<string>();

export function useLaunchAsks(asks: LaunchAsks, ready: boolean, chat: ChatController, draft: DraftController, cursor: () => Promise<DraftCursor | null>): void {
  const { client } = useAi();
  const asked = useRef(false);
  const applied = useRef(false);
  const askAtLaunch = useEffectEvent(() => {
    if (!ready || asked.current) return;
    asked.current = true;
    if (asks.ask && !already.has(asks.ask)) {
      already.add(asks.ask);
      void chat.send(asks.ask, null);
    }
    if (asks.draft) {
      // The editor takes a moment to load before it can say where its caret is; a screen that goes away first never hears back.
      const direction = asks.draft;
      setTimeout(
        () =>
          void cursor().then(async (where) => {
            note('draft-ask.json', { step: 'cursor', where });
            if (already.has(direction)) return;
            already.add(direction);
            const asked = await draft.ask(direction, where);
            note('draft-ask.json', { step: 'asked', where, asked });
            setTimeout(() => void draft.load().then((state) => note('draft-state.json', state ?? { none: true, error: client?.lastError })), 9000);
          }),
        7000,
      );
    }
  });
  useEffect(() => askAtLaunch(), [ready, asks.ask, asks.draft, chat, draft]);
  const applyAtLaunch = useEffectEvent(() => {
    if (!asks.apply || applied.current || chat.running || !chat.current) return;
    const open = chat.current.turns.flatMap((turn) => turn.proposals).find((proposal) => proposal.status === 'open');
    if (!open) return;
    applied.current = true;
    void chat.decide(proposalView(open), 'apply');
  });
  const talk = chat.current;
  useEffect(() => applyAtLaunch(), [asks.apply, chat, talk, chat.running]);
}
