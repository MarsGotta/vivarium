// What the syncs brought that she did not do on this device (E16): taken from the engine as it arrives, held until she stops
// writing, and joined into one notice with what she has not closed yet. It is told of the open tree only; what waits on the device
// goes with its text in any of them.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { Space } from 'vivarium-bridge';
import type { OutsideFile, OutsideNotice, OutsidePassage, RootType } from '@engine/bindings';

import { joinedFiles, outsideRow, type OutsideRow } from '@ui/rules/writing/outside-files';
import { editorPlace, type Place } from './part-session';
import { readCatalogue } from '../../space/roots-reads';
import { followText, textsOf } from '../../space/held-root-text';
import { followWords, wordsOf } from '../../space/held-words';
import { outcomeOfCall } from '../../space/reviewed';
import { useSpace } from '../../space/space-context';
import { leftToQuiet } from '../../platform/typing';

/** How long after her last key the notice waits, as on the desktop. */
export const WRITING_MS = 3_000;

export interface Arrivals {
  readonly notice: OutsideNotice | null;
  /** How many times news joined the notice: each time it is a notice she has not looked at. */
  readonly round: number;
  readonly rows: readonly OutsideRow[];
  /** «Ver qué cambió» of a row; `'unread'` when it cannot be read. */
  readonly passages: (id: string) => readonly OutsidePassage[] | 'unread';
  /** «Volver a la de antes»: whether it could. */
  readonly takeBack: (id: string) => boolean;
  readonly close: () => void;
}

/** Where `path` is once `from` (a file, or a folder with all it holds) is at `to`; null when it is not one of its files. */
const movedPath = (path: string, from: string, to: string): string | null => (path === from || path.startsWith(`${from}/`) ? to + path.slice(from.length) : null);

/** The work and the file of a path of the space. */
function inWork(path: string): { readonly work: string; readonly file: string } {
  const at = path.indexOf('/');
  return { work: path.slice(0, at), file: path.slice(at + 1) };
}

/**
 * What no file has yet goes with its text to where a sync or the copy took it, one after another as they went. The part in the editor is
 * left to its session as long as the engine says where it is (`PartSession`), and nothing is put where the session has it, nor where it
 * goes.
 */
function takeAlong(space: Pick<ReturnType<typeof Space.open>, 'linkedSpace' | 'openPlace' | 'takeMoved'>): void {
  const mine = space.linkedSpace?.() ?? null;
  const [had, now] = [editorPlace(), JSON.parse(space.openPlace() ?? 'null') as Place | null].map((place) => place && `${place.work}/${place.part}`);
  for (const [from, to] of JSON.parse(space.takeMoved()) as [string, string][]) {
    /** Takes what waits at `path` where the move left it, if it left it anywhere the session does not have. */
    const goes = (path: string, take: (was: ReturnType<typeof inWork>, is: ReturnType<typeof inWork>) => void): void => {
      const at = movedPath(path, from, to);
      if (at !== null && at !== had && at !== now && !(now && path === had)) take(inWork(path), inWork(at));
    };
    for (const { work, part } of wordsOf(mine)) {
      goes(`${work}/${part}`, (was, is) => followWords({ space: mine, work: was.work, part: was.file }, { space: mine, work: is.work, part: is.file }));
    }
    for (const { work, root } of textsOf(mine)) {
      goes(`${work}/${root}`, (was, is) => followText({ space: mine, work: was.work, root: was.file }, { space: mine, work: is.work, root: is.file }));
    }
  }
}

export function useArrivals(): Arrivals {
  const { space, reading, current, arrivals } = useSpace();
  const [notice, setNotice] = useState<OutsideNotice | null>(null);
  const [round, setRound] = useState(0);
  const work = current?.id ?? null;
  const open = useRef(work);
  open.current = work;
  /** Taken from the engine and not shown yet: she is writing. */
  const waiting = useRef<OutsideNotice | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const show = useCallback(() => {
    clearTimeout(timer.current);
    const news = waiting.current;
    if (!news) return;
    const left = leftToQuiet(WRITING_MS);
    if (left > 0) {
      timer.current = setTimeout(show, left);
      return;
    }
    waiting.current = null;
    setRound((n) => n + 1);
    setNotice((before) => ({ ...news, files: joinedFiles(before?.workId === news.workId ? before.files : [], news.files) }));
  }, []);

  useEffect(() => {
    if (!space || !work) return;
    let news: OutsideNotice | undefined;
    try {
      news = (JSON.parse(space.takeArrived()) as OutsideNotice[]).find((one) => one.workId === work);
      takeAlong(space);
    } catch {
      // The record of errors has it.
    }
    if (!news) return;
    const held = waiting.current?.workId === work ? waiting.current.files : [];
    waiting.current = { ...news, files: joinedFiles(held, news.files) };
    show();
  }, [space, work, arrivals, show]);

  useEffect(() => {
    if (waiting.current && waiting.current.workId !== work) waiting.current = null;
    setNotice((held) => (held && held.workId !== work ? null : held));
  }, [work]);
  useEffect(() => () => clearTimeout(timer.current), []);

  const view = work && reading ? reading.views[work] : undefined;
  let types: readonly RootType[] = [];
  if (notice && space && notice.files.some((file) => file.place === 'root')) {
    try {
      types = readCatalogue(space, notice.workId).types;
    } catch {
      // The rows go without their type's mark.
    }
  }
  const rows = notice && view && notice.workId === work ? notice.files.map((file: OutsideFile) => outsideRow(file, { nodes: view.nodes, documents: view.documents, types })) : [];

  const passages = useCallback(
    (id: string): readonly OutsidePassage[] | 'unread' => {
      if (!space || !open.current) return 'unread';
      try {
        return JSON.parse(space.arrivedPassages(open.current, id)) as OutsidePassage[];
      } catch {
        return 'unread';
      }
    },
    [space],
  );
  const takeBack = useCallback(
    (id: string): boolean => {
      if (!space || !open.current) return false;
      const at = open.current;
      if (outcomeOfCall(() => space.takeBackArrived(at, id)).kind !== 'done') return false;
      setNotice((held) => {
        const files = held?.files.filter((file) => file.id !== id) ?? [];
        return held && files.length ? { ...held, files } : null;
      });
      return true;
    },
    [space],
  );
  const close = useCallback(() => setNotice(null), []);
  return { notice: notice && notice.workId === work ? notice : null, round, rows, passages, takeBack, close };
}
