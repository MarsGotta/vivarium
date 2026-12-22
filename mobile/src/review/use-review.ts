// Reviewing the part on the phone: its comments, the checks that need no model, the mentions the text draws and publishing. Every
// read and every change goes through the engine's store over the revision of the text she saved, so the screen first lets what she
// typed be saved; nothing here writes her words except what she accepts or asks for.
import { useCallback, useEffect, useRef, useState, type RefObject } from 'react';
import type { Space } from 'vivarium-bridge';

/** What `Space.open` returns: the bridge's handle on an open author space. */
type SpaceHandle = ReturnType<typeof Space.open>;
import type {
  CommentAction,
  CommentCard,
  CommentRange,
  CommentReceipt,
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
} from '@engine/bindings';

import type { EditorHandle } from '../editor/EditorView';
import { attempt } from '../lib/review-bridge';
import { nowSeconds, today } from '../model/clock';
import type { PartSaver } from '../model/saver';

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
}

/** Why a change did not happen: the text moved on, or the folder did not take it. */
export type Trouble = 'stale' | 'failed';

/** A time as the engine's decision log asks for it, on the author's clock. */
function nowIso(): string {
  return new Date(nowSeconds() * 1000).toISOString();
}

export type CommentsController = ReturnType<typeof useComments>;
export type CheckController = ReturnType<typeof useCheck>;

/** The text she saved, settled: what she typed is saved first, and nothing is read or changed while she has a choice to make. */
async function settled(saver: RefObject<PartSaver | null>): Promise<string | null> {
  const current = saver.current;
  if (!current) return null;
  await current.flush();
  return current.state === 'unsaved' || current.changedOutside ? null : current.revision;
}

function newId(): string {
  const hex = (count: number): string => Array.from({ length: count }, () => Math.floor(Math.random() * 16).toString(16)).join('');
  return `${hex(8)}-${hex(4)}-4${hex(3)}-8${hex(3)}-${hex(12)}`;
}

/** The comments of the part: read, noted, resolved, accepted, rejected and deleted. */
export function useComments(ports: ReviewPorts) {
  const { space, work, part, editor, saver } = ports;
  const [cards, setCards] = useState<CommentCard[] | null>(null);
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
    if (!space || revision === null) return;
    const out = attempt<CommentCard[]>(() => space.partComments(work, part, revision));
    if (out.kind === 'done') show(out.value);
    else if (out.kind === 'stale') setTrouble({ id: null, kind: 'stale' });
  }, [space, work, part, saver, show]);

  /** The author moved to another part: nothing of the last one stays. */
  useEffect(() => {
    setCards(null);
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
          setTrouble({ id: action.id, kind: out.kind });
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
    async (text: string): Promise<boolean> => {
      if (!draft || !text.trim()) return false;
      const result = await perform({ kind: 'note', id: draft.id, ranges: draft.ranges, text: text.trim() });
      if (result !== 'done') return false;
      setActive(draft.id);
      activeNow.current = draft.id;
      editor.current?.send({ type: 'activate', id: draft.id, reveal: false });
      setDraft(null);
      return true;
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

  return { cards, active, trouble, busy, draft, setDraft, load, perform, begin, keep, select, show };
}

/** What the check found in the saved part, with no model: the norm's slips, the names that look like roots, the story's warnings. */
export function useCheck(ports: ReviewPorts) {
  const { space, work, part, editor, saver } = ports;
  const [report, setReport] = useState<NormReport | null>(null);
  const [names, setNames] = useState<UnknownNameCard[]>([]);
  const [warnings, setWarnings] = useState<StoryWarning[]>([]);
  const [stale, setStale] = useState(false);
  const [step, setStep] = useState<number | null>(null);
  const [change, setChange] = useState<{ before: string; after: string } | null>(null);
  const [trouble, setTrouble] = useState<Trouble | null>(null);
  const [busy, setBusy] = useState(false);
  const [paragraphs, setParagraphs] = useState(0);

  const clear = useCallback(() => {
    setReport(null);
    setNames([]);
    setWarnings([]);
    setStale(false);
    setStep(null);
    setChange(null);
    setTrouble(null);
    editor.current?.send({ type: 'norm', slips: [], current: null });
    editor.current?.send({ type: 'unknownNames', words: [] });
  }, [editor]);

  /** The part was left or the panel closed: the underlines go. */
  useEffect(() => clear, [work, part]); // eslint-disable-line react-hooks/exhaustive-deps

  const show = useCallback(
    (slips: readonly NormSlip[], current: number | null) => {
      editor.current?.send({ type: 'norm', slips: [...slips], current });
    },
    [editor],
  );

  const run = useCallback(async (): Promise<void> => {
    const revision = await settled(saver);
    if (!space || revision === null) {
      setTrouble('stale');
      return;
    }
    setBusy(true);
    setTrouble(null);
    try {
      const out = attempt<NormReport>(() => space.checkNorm(work, part, today()));
      if (out.kind !== 'done') {
        setTrouble(out.kind);
        return;
      }
      const found = attempt<UnknownNameCard[]>(() => space.unknownNames(work, part, [...(ports.flagged?.() ?? [])]));
      const story = attempt<StoryWarning[]>(() => space.storyWarnings(work, part));
      setReport(out.value);
      setNames(found.kind === 'done' ? found.value : []);
      setWarnings(story.kind === 'done' ? story.value : []);
      setStale(false);
      setStep(null);
      setChange(null);
      show(out.value.slips, null);
      editor.current?.send({ type: 'unknownNames', words: found.kind === 'done' ? found.value.map((card) => card.word) : [] });
      const review = await editor.current?.ask({ kind: 'review' });
      setParagraphs(review?.paragraphs ?? 0);
    } finally {
      setBusy(false);
    }
  }, [space, work, part, saver, editor, show, ports]);

  /** She typed since the check: what it found no longer describes the text. */
  const markStale = useCallback(() => {
    setStale((was) => {
      if (report && !was) {
        setStep(null);
        setChange(null);
        editor.current?.send({ type: 'norm', slips: [], current: null });
      }
      return report !== null ? true : was;
    });
  }, [report, editor]);

  const go = useCallback(
    async (to: number | null) => {
      setStep(to);
      if (!report || to === null) {
        setChange(null);
        show(report?.slips ?? [], null);
        return;
      }
      const slip = report.slips[to];
      if (!slip) return;
      show(report.slips, to);
      const answer = await editor.current?.ask({ kind: 'normChange', slip });
      setChange(answer?.change ?? null);
    },
    [report, show, editor],
  );

  /** «Arreglar todo» or, with `only`, «Arreglar esta»: the engine writes the slips' own bytes and nothing else. */
  const fix = useCallback(
    async (only: number | null): Promise<void> => {
      if (!space || !report || stale || busy) return;
      const slips = only === null ? report.slips : report.slips.slice(only, only + 1);
      if (slips.length === 0) return;
      setBusy(true);
      setTrouble(null);
      try {
        const revision = await settled(saver);
        if (revision === null || revision !== report.revision) {
          setStale(true);
          return;
        }
        const placements = (await editor.current?.ask({ kind: 'normPlacements', slips }))?.placements ?? [];
        const out = attempt<SaveReceipt>(() =>
          space.fixNorm(work, part, report.revision, JSON.stringify(placements), only === null ? undefined : JSON.stringify(slips[0])),
        );
        if (out.kind !== 'done') {
          setStale(true);
          setTrouble(out.kind);
          return;
        }
        saver.current?.written(out.value.revision, { words: saver.current.reading?.words ?? 0, readingMinutes: out.value.readingMinutes });
        editor.current?.send({ type: 'applyNorm', slips });
      } finally {
        setBusy(false);
      }
      setStep(null);
      setChange(null);
      await run();
    },
    [space, report, stale, busy, saver, editor, work, part, run],
  );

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

  return { report, names, warnings, stale, step, change, trouble, busy, paragraphs, run, clear, markStale, go, fix, alias, ignore };
}

/** What marking the part as published asks and does. */
export function usePublish(ports: ReviewPorts) {
  const { space, work, part, editor, saver, reread } = ports;
  const [info, setInfo] = useState<PublishInfo | null>(null);
  const [trouble, setTrouble] = useState<Trouble | null>(null);
  const [busy, setBusy] = useState(false);

  const read = useCallback(async (): Promise<boolean> => {
    const revision = await settled(saver);
    if (!space || revision === null) {
      setTrouble('stale');
      return false;
    }
    const out = attempt<PublishInfo>(() => space.publishInfo(work, part));
    if (out.kind !== 'done') {
      setTrouble(out.kind);
      return false;
    }
    setTrouble(null);
    setInfo(out.value);
    return true;
  }, [space, work, part, saver]);

  const mark = useCallback(async (): Promise<boolean> => {
    if (busy) return false;
    setBusy(true);
    try {
      const revision = await settled(saver);
      if (!space || revision === null) {
        setTrouble('stale');
        return false;
      }
      const review = (await editor.current?.ask({ kind: 'review' }))?.review ?? null;
      const out = attempt<PublishReceipt>(() => space.publishPart(work, part, undefined, revision, today(), review ? JSON.stringify(review) : undefined));
      if (out.kind !== 'done') {
        setTrouble(out.kind);
        return false;
      }
      saver.current?.written(out.value.revision, { words: saver.current.reading?.words ?? 0, readingMinutes: out.value.readingMinutes });
      setInfo(null);
      reread();
      return true;
    } finally {
      setBusy(false);
    }
  }, [busy, space, work, part, saver, editor, reread]);

  return { info, trouble, busy, read, mark, cancel: () => setInfo(null) };
}

/** The roots a mention can name, and the names of the roots drawn in the text. */
export function useMentions(ports: ReviewPorts) {
  const { space, work, part, editor } = ports;
  const [catalogue, setCatalogue] = useState<RootCatalogue | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const spaceRef = useRef(space);
  spaceRef.current = space;

  const loadRoots = useCallback((): RootCatalogue | null => {
    if (!space) return null;
    try {
      const read = JSON.parse(space.roots(work)) as RootCatalogue;
      setCatalogue(read);
      return read;
    } catch {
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

  return { catalogue, loadRoots, refresh, later };
}
