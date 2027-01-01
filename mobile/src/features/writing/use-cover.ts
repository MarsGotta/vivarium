// The header image of the open part on the phone and the tablet: what it is now, what failed and what can be taken back. Every
// change goes through the engine's store over the revision of the text she saved, so what she typed is saved first; the text
// itself is never touched.
import { useCallback, useEffect, useRef, useState } from 'react';
import { es } from '@ui/copy/es';
import type { PartCoverReceipt } from '@engine/bindings';

import { keepInPhotos, pickPicture } from './cover-sources';
import { outcomeOfCall, type ReviewedLike } from '../../space/reviewed';
import { useStill } from '../../platform/use-still';
import { useLate } from '../../platform/use-wait';
import type { Device } from '../../copy/copy';
import { NO_COVER, refusalOf, type CoverProblem, type HeldCover, type SourceId } from './cover-model';
import { SHOW_AFTER } from '../../platform/waits';
import { useNotice } from '../../ui/board';
import { settled, type ReviewPorts } from '../../editor/part-ports';

export interface CoverFailure {
  readonly kind: CoverProblem;
  /** Tries the same again, when the write is what failed. */
  readonly again?: () => void;
}

type Change = (revision: string) => ReviewedLike;

/** What is open over the part for its image, and where it was touched. */
export interface CoverPopup {
  readonly kind: 'sources' | 'actions' | 'describe';
  readonly spot: CoverSpot;
}

/** The edges of what she touched, in the window. */
export interface CoverSpot {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/**
 * The one popup of the header image. What is chosen in it waits until it has gone: iOS presents no picker over a sheet that is
 * still leaving.
 */
function usePopup() {
  const [popup, setPopup] = useState<CoverPopup | null>(null);
  /** What was open stays in `popup` while it leaves. */
  const [open, setOpen] = useState(false);
  const after = useRef<(() => void) | null>(null);
  const show = useCallback((kind: CoverPopup['kind'], spot: CoverSpot) => {
    setPopup({ kind, spot });
    setOpen(true);
  }, []);
  const close = useCallback((then?: () => void) => {
    after.current = then ?? null;
    setOpen(false);
  }, []);
  const gone = useCallback(() => {
    const next = after.current;
    after.current = null;
    next?.();
  }, []);
  return { popup, open, show, close, gone };
}

/** What is read of the part's header image, asked again whenever the part or the space was read again. */
function useHeld({ space, work, part }: ReviewPorts, read: unknown, again: unknown, still: () => boolean) {
  const [held, setHeld] = useState<HeldCover>(NO_COVER);
  /** The file did not load although it was said to be there. */
  const [lost, setLost] = useState(false);
  const load = useCallback((): HeldCover => {
    let next = NO_COVER;
    try {
      if (space) next = JSON.parse(space.partCover(work, part)) as HeldCover;
    } catch {
      next = NO_COVER;
    }
    if (still()) {
      setHeld(next);
      setLost(false);
    }
    return next;
  }, [space, work, part, still]);
  useEffect(() => void load(), [load, read, again]);
  const lose = useCallback(() => setLost(true), []);
  return { held, load, missing: held.cover !== null && (held.file === null || lost), lose };
}

/**
 * The description is saved as she writes it, so the next words can come while the ones before are still going to disk. They wait,
 * and only the last of them is written.
 */
function useDescribe({ space, work, part }: ReviewPorts, load: () => HeldCover, write: (change: Change) => Promise<boolean>, idle: () => Promise<unknown>) {
  const next = useRef<{ words: string; change: Change } | null>(null);
  const draining = useRef(false);
  const drain = useCallback(async () => {
    draining.current = true;
    try {
      while (next.current) {
        await idle();
        const latest = next.current;
        next.current = null;
        if (latest.words !== (load().cover?.alt ?? '')) await write(latest.change);
      }
    } finally {
      draining.current = false;
    }
  }, [load, write, idle]);
  return useCallback(
    (words: string): void => {
      next.current = { words, change: (revision) => space!.describePartCover(work, part, words, revision) };
      if (!draining.current) void drain();
    },
    [space, work, part, drain],
  );
}

/** Writes one change of the header over her saved text, and says why when it could not. */
function useWrite(ports: ReviewPorts, load: () => HeldCover, fail: (failure: CoverFailure | null) => void) {
  const { saver } = ports;
  const [busy, setBusy] = useState(false);
  const working = useRef(false);
  /** Ends when the change being written has, if there is one. */
  const running = useRef<Promise<unknown>>(Promise.resolve());
  const write = useCallback(
    async function run(change: Change): Promise<boolean> {
      if (working.current) return false;
      working.current = true;
      setBusy(true);
      fail(null);
      try {
        const revision = await settled(saver);
        const out = revision === null ? null : outcomeOfCall<PartCoverReceipt>(() => change(revision));
        if (out?.kind === 'done') {
          saver.current?.written(out.value.revision);
          return true;
        }
        const kind = out?.kind === 'failed' ? refusalOf(out.detail) : 'save';
        fail({ kind, ...(kind === 'save' ? { again: () => void run(change) } : {}) });
        return false;
      } finally {
        load();
        working.current = false;
        setBusy(false);
      }
    },
    [saver, load, fail],
  );
  const start = useCallback(
    (change: Change): Promise<boolean> => {
      if (working.current) return Promise.resolve(false);
      const out = write(change);
      running.current = out.catch(() => undefined);
      return out;
    },
    [write],
  );
  const idle = useCallback(() => running.current, []);
  return { write: start, idle, saving: useLate(busy, SHOW_AFTER) };
}

export type CoverController = ReturnType<typeof useCover>;

/**
 * `opened` is the part as the screen read it: another reading of it (another part, or the file changed outside) makes another
 * object, and then nothing of before can be taken back.
 */
export function useCover(ports: ReviewPorts, opened: object | null, read: unknown, device: Device) {
  const { space, work, part } = ports;
  const still = useStill(`${work}/${part}`);
  const { held, load, missing, lose } = useHeld(ports, read, opened, still);
  const [failure, setFailure] = useState<CoverFailure | null>(null);
  /** What failed is said over the part it was asked in, and over no other she has gone to since. */
  const fail = useCallback((next: CoverFailure | null) => void (still() && setFailure(next)), [still]);
  const popup = usePopup();
  const { close } = popup;
  const { write, idle, saving } = useWrite(ports, load, fail);
  const save = useDescribe(ports, load, write, idle);
  /** What was typed over a part she has left since goes into no other. */
  const describe = useCallback((words: string) => void (still() && save(words)), [still, save]);
  const { notice, say, hush } = useNotice();
  const now = useRef(opened);
  now.current = opened;

  useEffect(() => {
    setFailure(null);
    close();
    hush();
  }, [work, part, close, hush]);

  /** The notice of a change, with its way back to what there was. */
  const offer = useCallback(
    (text: string, before: HeldCover) => {
      if (!still()) return;
      const at = now.current;
      const undo = () => {
        if (at !== now.current) return say({ text: es.calendar.changedSince });
        void write((revision) => space!.restorePartCover(work, part, JSON.stringify(before.cover), revision));
      };
      say({ text, action: es.cover.undo, act: undo, done: true });
    },
    [space, work, part, still, write, say],
  );

  const choose = useCallback(
    async function from(source: SourceId): Promise<void> {
      const out = await pickPicture(source);
      // A picture that is still coming from iCloud leaves her time to go to another part, and only the open one takes an image.
      if (out.kind === 'cancelled' || !still()) return;
      if (out.kind !== 'picked') {
        fail(out.kind === 'denied' ? { kind: 'cameraDenied' } : { kind: 'save', again: () => void from(source) });
        return;
      }
      const before = load();
      // An older «Deshacer» would undo over this change.
      hush();
      const done = await write((revision) => space!.putPartCover(work, part, out.path, out.name, revision));
      if (done && before.cover) offer(es.cover.changed, before);
    },
    [space, work, part, still, fail, load, write, offer, hush],
  );

  const remove = useCallback(async () => {
    const before = load();
    hush();
    if (await write((revision) => space!.removePartCover(work, part, revision))) offer(es.cover.removed, before);
  }, [space, work, part, load, write, offer, hush]);

  const keep = useCallback(
    async function again(): Promise<'done' | 'denied' | 'failed'> {
      const file = load().file;
      fail(null);
      const out = file === null ? 'failed' : await keepInPhotos(file);
      if (out === 'done') say({ text: es.statusBar.saved, done: true });
      else if (out === 'denied') fail({ kind: 'photosDenied' });
      else if (out === 'failed') fail({ kind: 'save', again: () => void again() });
      return out;
    },
    [load, say, fail],
  );

  return { held, missing, lose, failure, saving, notice, hush, ...popup, choose, remove, describe, keep, device };
}
