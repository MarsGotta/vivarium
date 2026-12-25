// The library's actions, each written by the engine as the desktop writes it, one after the other in the order she asks for them.
import { useCallback, useState } from 'react';

import { es, fill } from '@ui/copy/es';
import type { LibraryOrder, TreeState } from '@engine/bindings';

import { askToTrash, type TrashSpace } from '../model/library-client';
import type { WorkSummary } from '../model/payload';
import { useNotice } from '../ui/board';
import { useHub } from './hub-context';
import { useSpace } from './space-context';
import { linksFor } from './mac-links';

const said = es.library.said;

function useOrder() {
  const { space } = useSpace();
  const [order, setShown] = useState<LibraryOrder>(() => {
    try {
      return space ? (JSON.parse(space.libraryOrder(undefined)) as LibraryOrder) : 'recent';
    } catch {
      return 'recent';
    }
  });
  const setOrder = useCallback(
    (next: LibraryOrder) => {
      setShown(next);
      try {
        space?.libraryOrder(next);
      } catch {
        // It is ordered as she asked until the app closes.
      }
    },
    [space],
  );
  return { order, setOrder };
}

export function useLibrary() {
  const { space, reload } = useSpace();
  const { mac } = useHub();
  const { notice, say, hush } = useNotice();
  const { order, setOrder } = useOrder();

  /** Does one change, says it and offers to take it back; a change that fails says so and touches nothing. */
  const change = useCallback(
    (work: WorkSummary, done: () => void, text: string, undo: () => void) => {
      const failed = { text: fill(said.failed, { title: work.title }) };
      try {
        done();
        say({
          text,
          action: es.library.undo,
          act: () => {
            try {
              undo();
              hush();
            } catch {
              say(failed);
            }
          },
        });
      } catch {
        say(failed);
      }
    },
    [say, hush],
  );

  const setState = (work: WorkSummary, state: TreeState) => {
    if (work.state === state) return;
    change(
      work,
      () => space?.setTreeState(work.id, state),
      fill(said.state, { title: work.title, state: es.library.states[state].name }),
      () => space?.setTreeState(work.id, work.state ?? undefined),
    );
  };

  const archive = (work: WorkSummary) =>
    change(work, () => space?.archiveTree(work.id, true, undefined), fill(said.archived, { title: work.title }), () => space?.archiveTree(work.id, false, undefined));

  const recover = (work: WorkSummary) =>
    change(work, () => space?.archiveTree(work.id, false, undefined), fill(said.recovered, { title: work.title }), () => space?.archiveTree(work.id, true, work.archivedOn ?? undefined));

  /** Why the name was not taken, in the desktop's words, or null once it is. */
  const rename = (work: WorkSummary, name: string): string | null => {
    const next = name.trim();
    if (next === '') return es.editableTitle.empty;
    if (next === work.title) return null;
    try {
      space?.renameTree(work.id, next);
      return null;
    } catch {
      return es.editableTitle.failed;
    }
  };

  /** Asks the Mac to send the tree to its Trash. Says why it stays, or null once it has gone from both. */
  const trash = async (work: WorkSummary): Promise<string | null> => {
    if (!space) return 'bad';
    const reason = await askToTrash(space as unknown as TrashSpace, () => linksFor(mac), work.id);
    if (reason !== 'done') return reason;
    say({ text: fill(said.trashed, { title: work.title }) });
    reload();
    return null;
  };

  return { order, setOrder, notice, hush, setState, archive, recover, rename, trash };
}

export type LibraryActions = ReturnType<typeof useLibrary>;
