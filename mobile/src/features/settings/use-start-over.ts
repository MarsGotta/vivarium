// «Empezar con otro espacio»: what is on this device and not on the Mac, and taking the space off it. The engine deletes only what she
// was told (`Leaving.stamp`), in one step; the app then opens the empty space and every screen begins again on it.
import { useCallback, useEffect, useState } from 'react';

import { parseLeaving, stampWith, type Leaving, type Unwritten } from './start-over';
import { stem } from '../phone/sync';
import { es } from '@ui/copy/es';
import { forgetTexts, textsOf } from '../../space/held-root-text';
import { fieldsOf, forgetFields } from '../../space/held-voice';
import { forgetWords, wordsOf } from '../../space/held-words';
import { noteStore } from '../notebook/note-store';
import { useSpace } from '../../space/space-context';
import { useSync } from '../phone/use-sync';

export type Ended = 'done' | 'busy' | 'changed' | 'failed';

/** What the sheet shows: what the engine counts, and what is in no file, with one stamp for both. */
export type Shown = Leaving & { readonly unwritten: readonly Unwritten[]; readonly engine: string };

export interface StartOver {
  /** What would be lost now; nothing until it is read, or when it could not be (`unread`). */
  readonly leaving: Shown | null;
  readonly unread: boolean;
  /** Takes off what she was shown and nothing else. When it says `done` the screens are already gone. */
  readonly start: () => Ended;
}

/** What she wrote in this space and no file has, once the notes have been tried again: what can still be written is not lost. */
function unwrittenIn(space: string | null): readonly Unwritten[] {
  return [
    ...noteStore.unwritten(),
    ...wordsOf(space).map(({ work, part, as }) => ({ work, key: part, title: as.label, changes: 0 })),
    ...textsOf(space).map(({ work, root }) => ({ work, key: root, title: stem(root), changes: 0 })),
    ...fieldsOf(space).map(({ field }) => ({ work: '', key: field, title: es.unsaved.where.voice, changes: 0 })),
  ];
}

function forget(space: string | null): void {
  noteStore.forget();
  forgetWords(space);
  forgetTexts(space);
  forgetFields(space);
}

export function useStartOver(open: boolean): StartOver {
  const { space, renew } = useSpace();
  const { state, running } = useSync();
  const [leaving, setLeaving] = useState<Shown | null>(null);

  const [unread, setUnread] = useState(false);

  const read = useCallback(() => {
    try {
      // Before the engine counts: a note written now is counted as it stands in its file.
      const unwritten = unwrittenIn(space?.linkedSpace() ?? null);
      const found = space ? parseLeaving(space.leaving()) : null;
      setLeaving(found && { ...found, unwritten, engine: found.stamp, stamp: stampWith(found.stamp, unwritten) });
      setUnread(found === null);
    } catch {
      setLeaving(null);
      setUnread(true);
    }
  }, [space]);

  // Read when the sheet opens, and again after each sync while it is open: less waits then, or nothing.
  useEffect(() => {
    if (open && !running) read();
  }, [open, running, state, read]);

  const start = useCallback((): Ended => {
    if (!space || !leaving) return 'failed';
    try {
      const id = space.linkedSpace() ?? null;
      if (stampWith(leaving.engine, unwrittenIn(id)) !== leaving.stamp) {
        read();
        return 'changed';
      }
      const ended = renew(() => {
        const how = space.startOver(leaving.engine) as Ended;
        // Before any screen binds the new space: nothing held for this one is written there.
        if (how === 'done') forget(id);
        return how;
      });
      if (ended !== 'done') read();
      return ended;
    } catch {
      read();
      return 'failed';
    }
  }, [space, leaving, renew, read]);

  return { leaving, unread, start };
}
