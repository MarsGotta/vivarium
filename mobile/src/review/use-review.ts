// Reviewing the part on the phone: its comments, the checks that need no model, the mentions the text draws and publishing. Every
// read and every change goes through the engine's store over the revision of the text she saved, so the screen first lets what she
// typed be saved; nothing here writes her words except what she accepts or asks for.
import { useCallback, useEffect, useMemo, useRef, useState, type RefObject } from 'react';
import { Clipboard } from 'react-native';
import type { Space } from 'vivarium-bridge';

/** What `Space.open` returns: the bridge's handle on an open author space. */
type SpaceHandle = ReturnType<typeof Space.open>;
import type {
  CommentAction,
  CommentCard,
  CommentRange,
  CommentReceipt,
  Comment,
  CopyReceipt,
  IgnoreEdit,
  NormReport,
  NormSlip,
  PublishInfo,
  PublishReceipt,
  RootCatalogue,
  SaveReceipt,
  StoryWarning,
  UnknownNameCard,
  MentionMark,
  ReviewReading,
} from '@engine/bindings';

import type { Answer } from '../../editor-web/protocol';
import type { EditorHandle } from '../editor/EditorView';
import { attempt } from '../lib/review-bridge';
import { nowIso, today } from '../model/clock';
import { nowSteps, plainSteps, type NowStep } from '../model/check';
import { review as words } from '../model/copy';
import type { PartSaver } from '../model/saver';
import type { Outcome } from '../model/waits';

export interface ReviewPorts {
  readonly space: SpaceHandle | null;
  readonly work: string;
  readonly part: string;
  readonly editor: RefObject<EditorHandle | null>;
  readonly saver: RefObject<PartSaver | null>;
  /** The part's file was written outside a save (marked published, or the Mac's change came): what waits is saved and the screen reads it again. */
  readonly reread: () => void | Promise<void>;
  /** The words the spelling check marks now: a repeated unknown name counts as one the check found. */
  readonly flagged?: () => readonly string[];
  /** The readings the work's kit offers, which name the comments. */
  readonly readings?: readonly ReviewReading[];
}

/** Why a change did not happen: the text moved on, or the folder did not take it. */
export type Trouble = 'stale' | 'failed';

/** What the button that asked for it says beside it. */
export const outcomeOf = (ended: 'done' | Trouble): Outcome => (ended === 'done' ? undefined : { failed: words.troubles[ended] });

export type CommentsController = ReturnType<typeof useComments>;
export type NowController = ReturnType<typeof useNow>;

/** The text she saved, settled: what she typed is saved first, and nothing is read or changed while she has a choice to make. */
export async function settled(saver: RefObject<PartSaver | null>): Promise<string | null> {
  const current = saver.current;
  if (!current) return null;
  await current.flush();
  return current.state === 'unsaved' || current.changedOutside ? null : current.revision;
}

export function newId(): string {
  const hex = (count: number): string => Array.from({ length: count }, () => Math.floor(Math.random() * 16).toString(16)).join('');
  return `${hex(8)}-${hex(4)}-4${hex(3)}-8${hex(3)}-${hex(12)}`;
}

/** The comments of the part: read, noted, resolved, accepted, rejected and deleted. */
export function useComments(ports: ReviewPorts) {
  const { space, work, part, editor, saver } = ports;
  const [cards, setCards] = useState<CommentCard[] | null>(null);
  /** The comments could not be read: with no cards and not this, they are still to come. */
  const [unread, setUnread] = useState(false);
  const [active, setActive] = useState<string | null>(null);
  const [trouble, setTrouble] = useState<{ id: string | null; kind: Trouble } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  /** The words she selected to comment on: the box that takes the note. */
  const [draft, setDraft] = useState<{ id: string; ranges: CommentRange[]; quote: string } | null>(null);
  const activeNow = useRef<string | null>(null);
  activeNow.current = active;

  const show = useCallback(
    (next: CommentCard[]) => {
      setCards(next);
      editor.current?.send({ type: 'comments', cards: next, active: activeNow.current });
    },
    [editor],
  );

  const load = useCallback(async (): Promise<void> => {
    const revision = await settled(saver);
    const out = space && revision !== null ? attempt<CommentCard[]>(() => space.partComments(work, part, revision)) : null;
    if (out?.kind === 'done') show(out.value);
    setUnread(out?.kind !== 'done');
  }, [space, work, part, saver, show]);

  /** The author moved to another part: nothing of the last one stays. */
  useEffect(() => {
    setCards(null);
    setUnread(false);
    setActive(null);
    setDraft(null);
    setTrouble(null);
  }, [work, part]);

  const perform = useCallback(
    async (action: CommentAction): Promise<'done' | Trouble> => {
      if (busy) return 'failed';
      setBusy(action.id);
      setTrouble(null);
      try {
        const revision = await settled(saver);
        if (!space || revision === null) return 'stale';
        const out = attempt<CommentReceipt>(() => space.commentAction(work, part, revision, JSON.stringify(action), today(), nowIso()));
        if (out.kind !== 'done') {
          if (out.kind === 'stale') void load();
          return out.kind;
        }
        const receipt = out.value;
        saver.current?.written(receipt.revision, receipt.reading_minutes === null ? undefined : { words: saver.current.reading?.words ?? 0, readingMinutes: receipt.reading_minutes });
        if (receipt.blocks && action.kind === 'accept') {
          editor.current?.send({ type: 'applyComment', blocks: receipt.blocks, ranges: action.ranges, before: revision, after: receipt.revision });
        }
        show(receipt.cards);
        if (!receipt.recorded) setTrouble({ id: action.id, kind: 'failed' });
        return 'done';
      } finally {
        setBusy(null);
      }
    },
    [busy, space, work, part, saver, editor, show, load],
  );

  /** She pressed «Comentar»: the words she selected get a box for the note; with nothing selected the list opens as it is. */
  const begin = useCallback(async (): Promise<boolean> => {
    const handle = editor.current;
    if (!handle) return false;
    const { selection } = await handle.ask({ kind: 'selection' });
    if (!selection) return false;
    setDraft({ id: newId(), ranges: selection.ranges, quote: selection.quote });
    return true;
  }, [editor]);

  const keep = useCallback(
    async (text: string): Promise<'done' | Trouble> => {
      if (!draft || !text.trim()) return 'failed';
      const result = await perform({ kind: 'note', id: draft.id, ranges: draft.ranges, text: text.trim() });
      if (result !== 'done') return result;
      setActive(draft.id);
      activeNow.current = draft.id;
      editor.current?.send({ type: 'activate', id: draft.id, reveal: false });
      setDraft(null);
      return 'done';
    },
    [draft, perform, editor],
  );

  const select = useCallback(
    (id: string | null, reveal = true) => {
      setActive(id);
      activeNow.current = id;
      editor.current?.send({ type: 'activate', id, reveal });
    },
    [editor],
  );

  return { cards, readings: ports.readings ?? [], unread, active, trouble, busy, draft, setDraft, load, perform, begin, keep, select, show };
}

interface Read {
  readonly report: NormReport;
  readonly names: readonly UnknownNameCard[];
  readonly warnings: readonly StoryWarning[];
}

type Told = Extract<Answer, { kind: 'normSteps' }>;

const NOTHING_TOLD: Pick<Told, 'spelled' | 'slips'> = { spelled: [], slips: [] };

/**
 * «Al momento», without AI: what Vivarium sees by itself in the saved part, read when the panel opens and again after each save,
 * with «Arreglar los N», «Uno a uno» and «Dejar así» as the desktop's panel does them.
 */
export function useNow(ports: ReviewPorts) {
  const { space, work, part, editor, saver } = ports;
  const [read, setRead] = useState<Read | null>(null);
  const [told, setTold] = useState(NOTHING_TOLD);
  /** What she said «Dejar así» to, for as long as this screen lives. */
  const [left, setLeft] = useState<ReadonlySet<string>>(new Set());
  const [position, setPosition] = useState<number | null>(null);
  const [trouble, setTrouble] = useState<Trouble | null>(null);
  const [busy, setBusy] = useState(false);
  const live = useRef(ports);
  live.current = ports;

  const steps = useMemo(() => nowSteps(told, left), [told, left]);
  const at = position === null || steps.length === 0 ? null : Math.min(position, steps.length - 1);

  const clear = useCallback(() => {
    setRead(null);
    setTold(NOTHING_TOLD);
    setPosition(null);
    setTrouble(null);
    editor.current?.send({ type: 'norm', slips: [], current: null });
    editor.current?.send({ type: 'unknownNames', words: [] });
  }, [editor]);

  /** The part was left: nothing of the last one stays. */
  useEffect(() => {
    clear();
    setLeft(new Set());
  }, [work, part, clear]);

  /** The sentences of what there is to correct, with the checker's first guess for each marked word. */
  const tell = useCallback(
    async (slips: readonly NormSlip[]): Promise<void> => {
      const guesses: Record<string, string> = {};
      for (const word of new Set(live.current.flagged?.() ?? [])) {
        const out = space ? attempt<string[]>(() => space.spellingSuggestions(word)) : null;
        const guess = out?.kind === 'done' ? out.value[0] : undefined;
        if (guess !== undefined) guesses[word] = guess;
      }
      const answer = await editor.current?.ask({ kind: 'normSteps', slips: [...slips], guesses });
      setTold(answer ?? NOTHING_TOLD);
    },
    [space, editor],
  );

  const run = useCallback(async (): Promise<Trouble | null> => {
    const revision = await settled(saver);
    if (!space || revision === null) {
      setTrouble('stale');
      return 'stale';
    }
    const out = attempt<NormReport>(() => space.checkNorm(work, part, today()));
    if (out.kind !== 'done') {
      setTrouble(out.kind);
      return out.kind;
    }
    const found = attempt<UnknownNameCard[]>(() => space.unknownNames(work, part, [...(live.current.flagged?.() ?? [])]));
    const story = attempt<StoryWarning[]>(() => space.storyWarnings(work, part));
    const names = found.kind === 'done' ? found.value : [];
    setRead({ report: out.value, names, warnings: story.kind === 'done' ? story.value : [] });
    setTrouble(null);
    editor.current?.send({ type: 'norm', slips: [...out.value.slips], current: null });
    editor.current?.send({ type: 'unknownNames', words: names.map((card) => card.word) });
    await tell(out.value.slips);
    return null;
  }, [space, work, part, saver, editor, tell]);

  /** Underlines the slips that are left, with the one she is on apart. */
  const mark = useCallback(
    (list: readonly NowStep[], on: number | null) => {
      const current = on === null ? null : list[on];
      const slips = list.flatMap((step) => (step.kind === 'norm' ? [step.slip] : []));
      editor.current?.send({ type: 'norm', slips, current: !current ? null : current.kind === 'norm' ? current.slip : current.target });
    },
    [editor],
  );

  /** What she types ends «Uno a uno», so that nothing moves the text under her hands. */
  const typed = useCallback(() => setPosition(null), []);

  const oneByOne = useCallback(() => {
    if (!steps.length) return;
    setPosition(0);
    mark(steps, 0);
  }, [steps, mark]);

  const endSteps = useCallback(() => {
    setPosition(null);
    mark(steps, null);
  }, [steps, mark]);

  /** «Dejar así»: what she is on stays as she wrote it, and the next one comes. */
  const leave = useCallback(() => {
    const step = at === null ? undefined : steps[at];
    if (!step || at === null) return;
    const kept = steps.filter(({ key }) => key !== step.key);
    setLeft((was) => new Set(was).add(step.key));
    const next = kept.length ? Math.min(at, kept.length - 1) : null;
    setPosition(next);
    mark(kept, next);
  }, [at, steps, mark]);

  /**
   * Corrects over the bytes the check read: the engine writes what the norm changes, and the corrected words are the editor's own
   * edit, in the same step of its history, saved as typing is.
   */
  const correct = useCallback(
    async (chosen: readonly NowStep[]): Promise<Outcome> => {
      if (!space || !read || busy || chosen.length === 0) return undefined;
      setBusy(true);
      try {
        const revision = await settled(saver);
        // The text is another than the one she was shown: it is read again, and nothing is written.
        if (revision === null || revision !== read.report.revision) {
          await run();
          return outcomeOf('stale');
        }
        const slips = chosen.flatMap((step) => (step.kind === 'norm' ? [step.slip] : []));
        const words = chosen.flatMap((step) => (step.kind === 'spelling' ? [{ target: step.target, correction: step.correction }] : []));
        if (slips.length) {
          const placements = (await editor.current?.ask({ kind: 'normPlacements', slips }))?.placements ?? [];
          const only = slips.length === read.report.slips.length ? undefined : JSON.stringify(slips);
          const out = attempt<SaveReceipt>(() => space.fixNorm(work, part, read.report.revision, JSON.stringify(placements), only));
          if (out.kind !== 'done') {
            await run();
            return outcomeOf(out.kind);
          }
          saver.current?.written(out.value.revision, { words: saver.current.reading?.words ?? 0, readingMinutes: out.value.readingMinutes });
        }
        editor.current?.send({ type: 'applyNorm', slips, words });
        // The page has told its edit, if it made one, by the time it answers: the save that follows takes it.
        await editor.current?.ask({ kind: 'passage' });
        await run();
        return undefined;
      } finally {
        setBusy(false);
      }
    },
    [space, read, busy, saver, editor, work, part, run],
  );

  const fixAll = useCallback(() => {
    setPosition(null);
    return correct(plainSteps(steps));
  }, [correct, steps]);

  const fixCurrent = useCallback(async (): Promise<Outcome> => {
    const step = at === null ? undefined : steps[at];
    return step ? correct([step]) : undefined;
  }, [at, steps, correct]);

  const alias = useCallback(
    (card: UnknownNameCard): boolean => {
      if (!space || !card.rootId) return false;
      const out = attempt<null>(() => space.addRootAlias(work, card.rootId as string, card.word));
      if (out.kind !== 'done') {
        setTrouble('failed');
        return false;
      }
      void run();
      return true;
    },
    [space, work, run],
  );

  const ignore = useCallback(
    (card: UnknownNameCard): boolean => {
      if (!space) return false;
      const edit: IgnoreEdit = { kind: 'name', word: card.word } as IgnoreEdit;
      const out = attempt<null>(() => space.ignoreName(work, JSON.stringify(edit)));
      if (out.kind !== 'done') {
        setTrouble('failed');
        return false;
      }
      void run();
      return true;
    },
    [space, work, run],
  );

  /** How many marked words she left as they are: they no longer count as misspellings. */
  const leftWords = nowSteps(told, new Set()).filter((step) => step.kind === 'spelling' && left.has(step.key)).length;

  return {
    report: read?.report ?? null,
    names: read?.names ?? [],
    warnings: read?.warnings ?? [],
    steps,
    at,
    leftWords,
    trouble,
    busy,
    run,
    clear,
    typed,
    oneByOne,
    endSteps,
    leave,
    fixAll,
    fixCurrent,
    alias,
    ignore,
  };
}

/** What marking the part as published asks and does, and the text ready to publish. */
export function usePublish(ports: ReviewPorts) {
  const { space, work, part, editor, saver, reread } = ports;
  const [info, setInfo] = useState<{ info: PublishInfo; slips: number; comments: readonly Comment[] } | null>(null);
  const [busy, setBusy] = useState(false);

  const read = useCallback(async (): Promise<'done' | Trouble> => {
    const revision = await settled(saver);
    if (!space || revision === null) return 'stale';
    const out = attempt<PublishInfo>(() => space.publishInfo(work, part));
    if (out.kind !== 'done') return out.kind;
    // What is left open is told where it can be read: publishing does not wait for either.
    const norm = attempt<NormReport>(() => space.checkNorm(work, part, today()));
    const cards = attempt<CommentCard[]>(() => space.partComments(work, part, revision));
    setInfo({ info: out.value, slips: norm.kind === 'done' ? norm.value.slips.length : 0, comments: cards.kind === 'done' ? cards.value.map(({ comment }) => comment) : [] });
    return 'done';
  }, [space, work, part, saver]);

  /** «Copiar el texto»: the part's saved text on the clipboard, as the desktop copies it. */
  const copy = useCallback(async (): Promise<{ kind: 'done'; receipt: CopyReceipt } | { kind: Trouble }> => {
    const revision = await settled(saver);
    if (!space || revision === null) return { kind: 'stale' };
    const out = attempt<{ plain: string; receipt: CopyReceipt }>(() => space.copyPart(work, part, today()));
    if (out.kind !== 'done') return { kind: out.kind };
    Clipboard.setString(out.value.plain);
    return { kind: 'done', receipt: out.value.receipt };
  }, [space, work, part, saver]);

  const mark = useCallback(async (): Promise<'done' | Trouble> => {
    if (busy) return 'failed';
    setBusy(true);
    try {
      const revision = await settled(saver);
      if (!space || revision === null) return 'stale';
      const review = (await editor.current?.ask({ kind: 'review' }))?.review ?? null;
      const out = attempt<PublishReceipt>(() => space.publishPart(work, part, undefined, revision, today(), review ? JSON.stringify(review) : undefined));
      if (out.kind !== 'done') return out.kind;
      saver.current?.written(out.value.revision, { words: saver.current.reading?.words ?? 0, readingMinutes: out.value.readingMinutes });
      setInfo(null);
      reread();
      return 'done';
    } finally {
      setBusy(false);
    }
  }, [busy, space, work, part, saver, editor, reread]);

  const cancel = useCallback(() => setInfo(null), []);

  return { info, busy, read, copy, mark, cancel };
}

/** The roots a mention can name, and the names of the roots drawn in the text. */
export function useMentions(ports: ReviewPorts) {
  const { space, work, part, editor } = ports;
  const [catalogue, setCatalogue] = useState<RootCatalogue | null>(null);
  /** The roots could not be read: with no catalogue and not this, they are still to come. */
  const [unread, setUnread] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const spaceRef = useRef(space);
  spaceRef.current = space;

  const loadRoots = useCallback((): RootCatalogue | null => {
    if (!space) return null;
    try {
      const read = JSON.parse(space.roots(work)) as RootCatalogue;
      setCatalogue(read);
      setUnread(false);
      return read;
    } catch {
      setUnread(true);
      return null;
    }
  }, [space, work]);

  /** Draws the names of the roots the text holds: the engine looks at every paragraph, with no model. */
  const refresh = useCallback(async (): Promise<void> => {
    const handle = editor.current;
    const current = spaceRef.current;
    if (!handle || !current) return;
    const { blocks } = await handle.ask({ kind: 'mentionBlocks' });
    const out = attempt<MentionMark[]>(() => current.partMentions(work, part, JSON.stringify(blocks)));
    if (out.kind === 'done') handle.send({ type: 'mentions', marks: out.value });
  }, [editor, work, part]);

  /** After a pause in typing: the names are looked for again. */
  const later = useCallback(
    (milliseconds = 900) => {
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => void refresh(), milliseconds);
    },
    [refresh],
  );
  useEffect(
    () => () => {
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  return { catalogue, unread, loadRoots, refresh, later };
}
