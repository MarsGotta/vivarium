// What she changes on the Escaleta's views (P19): each change is one call to the desktop's own `outline_change`, read again afterwards
// and sent to the Mac. A move lands at once and can be taken back; when it broke the order of the days it asks, once, what to do with
// the unit's date, as the desktop's store does.
import { useCallback, useState } from 'react';
import { Alert } from 'react-native';
import type { BranchMove, OutlineChange, OutlineMoveCheck, OutlineReceipt } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { dayQuestion, type DayQuestion } from '@ui/rules/outline-edit';

import { useSpace } from './space-context';
import { useSync } from './use-sync';

/** A move that broke the order of the days, landed, with its question still open. */
export interface AskingDay extends DayQuestion {
  readonly unit: string;
  readonly undo: string;
}

/** What a move said, with the way back. */
export interface Moved {
  readonly text: string;
  readonly undo: string;
}

export interface OutlineEdit {
  /** Null when nothing was written; the failure has been said. */
  readonly change: (change: OutlineChange) => OutlineReceipt | null;
  readonly move: (branch: string, action: BranchMove, station?: string) => void;
  readonly moved: Moved | null;
  readonly dismiss: () => void;
  readonly undo: () => void;
  readonly asking: AskingDay | null;
  readonly answer: (follow: boolean) => void;
  readonly takeBack: () => void;
}

const copy = es.outlineViews;

export function useOutlineEdit(work: string, reload: () => void): OutlineEdit {
  const { space, reload: reloadSpace } = useSpace();
  const sync = useSync();
  const [asking, setAsking] = useState<AskingDay | null>(null);
  const [moved, setMoved] = useState<Moved | null>(null);

  const written = useCallback(() => {
    reload();
    reloadSpace();
    sync.now('saved');
  }, [reload, reloadSpace, sync]);

  const change = useCallback(
    (one: OutlineChange): OutlineReceipt | null => {
      if (!space) return null;
      try {
        const receipt = JSON.parse(space.outlineChange(work, JSON.stringify(one))) as OutlineReceipt;
        written();
        return receipt;
      } catch {
        Alert.alert(copy.changeFailed);
        reload();
        return null;
      }
    },
    [space, work, written, reload],
  );

  const takeToken = useCallback(
    (token: string) => {
      if (!space) return;
      try {
        space.outlineUndo(work, token);
        written();
      } catch {
        Alert.alert(copy.changeFailed);
        reload();
      }
    },
    [space, work, written, reload],
  );

  const move = useCallback(
    (branch: string, action: BranchMove, station?: string) => {
      let check: OutlineMoveCheck | null = null;
      try {
        check = space ? (JSON.parse(space.outlineMoveCheck(work, branch, JSON.stringify(action))) as OutlineMoveCheck) : null;
      } catch {
        check = null;
      }
      const receipt = change({ kind: 'move', branch, action });
      const { id, undo } = receipt ?? {};
      if (!id || !undo) return;
      const question = check && dayQuestion(check);
      const card = check?.part ?? '';
      if (question) setAsking({ ...question, unit: id, undo });
      else setMoved({ text: station ? fill(copy.movedTo, { card, station }) : fill(copy.movedHere, { card }), undo });
    },
    [space, work, change],
  );

  const answer = (follow: boolean) => {
    setAsking(null);
    if (asking) change({ kind: 'day', branch: asking.unit, day: follow ? asking.follow : asking.keep, after: asking.undo });
  };
  const takeBack = () => {
    setAsking(null);
    if (asking) takeToken(asking.undo);
  };
  const undo = () => {
    setMoved(null);
    if (moved) takeToken(moved.undo);
  };
  return { change, move, moved, dismiss: () => setMoved(null), undo, asking, answer, takeBack };
}
