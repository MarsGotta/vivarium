// Her voice and the changes she makes to it here: each one is the desktop's own `change_voice`, written at once and sent to the Mac.
import { useCallback, useState } from 'react';
import type { VoiceAction, VoiceKindView, VoiceView } from '@engine/bindings';

import { parseVoice } from './voice-model';
import { useSpace } from '../../space/space-context';
import { useRead } from '../../space/use-read';

export interface Voices {
  readonly view: VoiceView | null;
  /** Whether it could not be read, or the last change could not be kept. */
  readonly failed: boolean;
  readonly unread: boolean;
  /** Whether the last change she made here was written. */
  readonly saved: boolean;
  /** The voice after the change, or null when nothing was written. */
  readonly change: (kind: string, make: (now: VoiceKindView) => VoiceAction | null) => VoiceView | null;
  /** A kind of writing as its files say now; none when they cannot be read. */
  readonly now: (kind: string) => VoiceKindView | undefined;
  /** «No soy yo»: what she refused is remembered and not proposed again. */
  readonly decline: (text: string) => void;
  readonly reload: () => void;
}

export function useVoice(): Voices {
  const { space } = useSpace();
  const read = useRead<VoiceView>(() => (space ? parseVoice(space.voice()) : undefined), [space]);
  const [failed, setFailed] = useState(false);
  const [saved, setSaved] = useState(false);
  const { reload } = read;
  const change = useCallback(
    (kind: string, make: (now: VoiceKindView) => VoiceAction | null): VoiceView | null => {
      if (!space) return null;
      try {
        // Read again first: the change is about what the files say now, not what was drawn.
        const found = parseVoice(space.voice()).kinds.find((one) => one.id === kind);
        const action = found ? make(found) : null;
        if (!action) return null;
        const view = parseVoice(space.changeVoice(kind, JSON.stringify(action)));
        setFailed(false);
        setSaved(true);
        reload();
        return view;
      } catch {
        setFailed(true);
        reload();
        return null;
      }
    },
    [space, reload],
  );
  const now = useCallback(
    (kind: string): VoiceKindView | undefined => {
      try {
        return space ? parseVoice(space.voice()).kinds.find((one) => one.id === kind) : undefined;
      } catch {
        return undefined;
      }
    },
    [space],
  );
  const decline = useCallback(
    (text: string) => {
      try {
        space?.declineVoice(text);
        reload();
      } catch {
        setFailed(true);
      }
    },
    [space, reload],
  );
  return { view: read.value, failed, unread: read.failed, saved, change, now, decline, reload };
}
