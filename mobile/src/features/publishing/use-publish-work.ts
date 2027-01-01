// «Publicar la obra…» on the phone and the tablet: what would go out, the two files made by the engine in the tree's folder of
// «Archivos › Vivarium», and the record that it was published.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { BookChoice, BookReceipt, BookSummary } from '@engine/bindings';
import { markRefused } from '@ui/rules/publishing/book';

import { treeFolder } from './outputs-folder';
import { useSpace } from '../../space/space-context';

/** «Si tarda menos de un segundo, no sale nada». */
const QUIET_MS = 1000;

export const PLAIN_CHOICE: BookChoice = { all: false, front: true, index: true, tables: true, sources: false };

export type Step =
  | { readonly kind: 'asking' }
  | { readonly kind: 'saving' }
  | { readonly kind: 'saved'; readonly receipt: BookReceipt };

/** What is said when the engine wrote nothing and said no more than that. */
function refused(work: string): BookReceipt {
  return { folder: null, picturesLeft: 0, files: [], failed: [{ name: `${work}.html`, why: 'other' }, { name: `${work}.pdf`, why: 'other' }] };
}

function useSummary(work: string) {
  const { space, reading } = useSpace();
  const [summary, setSummary] = useState<BookSummary | null>(null);
  const [unread, setUnread] = useState(false);
  useEffect(() => {
    let there = true;
    void (async () => {
      try {
        const next = space ? (JSON.parse(await space.bookSummary(work)) as BookSummary) : null;
        if (there) setSummary(next);
      } catch {
        if (there) setUnread(true);
      }
    })();
    return () => {
      there = false;
    };
  }, [space, reading, work]);
  return { space, summary, unread };
}

type Space = ReturnType<typeof useSummary>['space'];

/** The two files, into `folder` or into the one written before. */
async function written(space: Space, work: string, choice: BookChoice, folder: string | null): Promise<BookReceipt> {
  try {
    return JSON.parse(await space!.saveBook(work, JSON.stringify(choice), folder ?? undefined)) as BookReceipt;
  } catch {
    return refused(work);
  }
}

export function usePublishWork(work: string) {
  const { space, summary, unread } = useSummary(work);
  const [choice, setChoice] = useState(PLAIN_CHOICE);
  const [step, setStep] = useState<Step>({ kind: 'asking' });
  const busy = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);

  /** `fresh` makes the tree's folder; trying again writes into the one written before. */
  const save = useCallback(
    async (fresh: boolean) => {
      if (busy.current || !summary) return;
      busy.current = true;
      const folder = fresh ? treeFolder(summary.title) : null;
      if (fresh && folder === null) {
        busy.current = false;
        return setStep({ kind: 'saved', receipt: refused(work) });
      }
      timer.current = setTimeout(() => setStep({ kind: 'saving' }), QUIET_MS);
      const receipt = await written(space, work, choice, folder);
      clearTimeout(timer.current);
      busy.current = false;
      // Cancelled in time, nothing was written: back to what goes out.
      const nothing = receipt.files.length === 0 && receipt.failed.length === 0;
      setStep(nothing ? { kind: 'asking' } : { kind: 'saved', receipt });
    },
    [space, summary, work, choice],
  );

  const cancel = () => space?.cancelBook();
  /** Why the work was not marked as published, or nothing when it was. */
  const mark = (): string | null => {
    const tag = space?.markBookPublished(work).tag;
    if (tag === 'Done') return null;
    return markRefused(tag === 'Stale' ? 'externalEditConflict' : null, summary?.recordUnread === true);
  };
  const pick = (change: Partial<BookChoice>) => setChoice((was) => ({ ...was, ...change }));
  return { summary, unread, choice, pick, step, save, cancel, mark };
}

export type PublishWorkState = ReturnType<typeof usePublishWork>;
