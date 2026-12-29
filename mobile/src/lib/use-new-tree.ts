// The state of «Nuevo árbol» (P3): the conversation she is starting, kept with the engine's `save_tree_draft` as soon as it holds
// anything, so that nothing she wrote is lost; its turns asked of the Mac through the same queue as the chat («Esperando a tu Mac»
// while the Mac is away); and the tree created through the phone's own store with `create_tree`, as the desktop creates it, which
// then goes to the Mac with the next sync, as a save does.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { es } from '@ui/copy/es';
import type { KitChoice, NewTreeOptions, RootDecision, SpeciesLevel, TreeDraft, ZeedField } from '@engine/bindings';
import { divisionLevels } from '@ui/rules/divisions';
import { complete } from '@ui/rules/level-form';

import type { Queued, Standing } from '../model/ai';
import { FREE, createError, discussCall, isEmpty, kitOf, named, newDraft, parseOptions, waitingTurns, withDecision, withField } from '../model/new-tree';
import { useAi } from './ai-context';
import { useSpace } from './space-context';
import { notifySaved } from './sync-events';
import { useEngine } from './use-fresh';

/** What the bridge's `Space` offers for this (`crates/mobile/src/new_tree.rs`). */
export interface TreeSpace {
  newTreeOptions(): string;
  newTreeOutline(kitId: string): boolean;
  saveTreeDraft(draftJson: string): void;
  discardTreeDraft(id: string): void;
  createTree(draftJson: string): string;
}

export interface NewTreeController {
  readonly options: NewTreeOptions | null;
  readonly kit: KitChoice | null;
  readonly draft: TreeDraft | null;
  readonly name: string;
  readonly setName: (name: string) => void;
  readonly chooseForm: (kitId: string, form: string) => void;
  /** How a free work is divided, from the outside in. */
  readonly divide: (levels: readonly SpeciesLevel[]) => void;
  /** The conversation holds turns or roots, which belong to its kit. */
  readonly locked: boolean;
  /** The name, kit and form are chosen: the engine takes the conversation. */
  readonly ready: boolean;
  readonly outline: boolean;
  /** The desktop's «Seguir sin IA»: the Semilla written by hand. */
  readonly manual: boolean;
  readonly setManual: (manual: boolean) => void;
  /** What she just sent, while the Mac is asked. */
  readonly sending: string | null;
  readonly waiting: readonly Queued[];
  readonly standing: Standing;
  readonly edited: readonly ZeedField[];
  readonly error: string | null;
  readonly saving: boolean;
  readonly send: (question: string) => Promise<boolean>;
  readonly editZeed: (key: ZeedField, value: string) => void;
  readonly decide: (index: number, decision: RootDecision) => void;
  /** Creates the tree; says the work's id when it was made. */
  /** Creates the tree; when it could not, why, unless there was nothing to create yet. */
  readonly create: () => Promise<{ readonly created: boolean; readonly reason: string | null }>;
  /** Leaves the screen: an empty conversation is kept nowhere, any other is kept to take up again. */
  readonly keep: () => void;
  readonly discardWaiting: (id: string) => void;
  readonly retryWaiting: (id: string) => void;
}

const bare = ({ id, singular, plural, gender, numbered }: SpeciesLevel): SpeciesLevel => ({ id, singular, plural, gender, numbered });

/** The details with another kind: a free work starts as loose texts, and no other kit takes levels. */
export function detailsOf({ levels, ...details }: TreeDraft['details'], kitId: string, form: string): TreeDraft['details'] {
  if (kitId !== FREE) return { ...details, kitId, form };
  return { ...details, kitId, form, levels: levels ?? divisionLevels('solo').map(bare) };
}

function useDraftState(tree: TreeSpace | null, resumeId: string | null) {
  const [options, setOptions] = useState<NewTreeOptions | null>(null);
  const [draft, setDraft] = useState<TreeDraft | null>(null);
  const [name, setNameText] = useState('');
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (!tree) return;
    try {
      const read = parseOptions(tree.newTreeOptions());
      const resumed = read.drafts.find((saved) => saved.id === resumeId) ?? null;
      const kit = read.kits[0];
      setOptions(read);
      setDraft(resumed ?? (kit ? newDraft(read.newDraftId, kit) : null));
      setNameText(resumed?.details.name ?? '');
    } catch {
      setError(es.newTree.error);
    }
  }, [tree, resumeId]);
  return { options, draft, setDraft, name, setNameText, error, setError };
}

export function useNewTree(resumeId: string | null): NewTreeController {
  const { space, reload } = useSpace();
  const ai = useAi();
  const tree = (space as unknown as TreeSpace | null) ?? null;
  const { options, draft, setDraft, name, setNameText, error, setError } = useDraftState(tree, resumeId);
  const [manual, setManual] = useState(false);
  const [sending, setSending] = useState<string | null>(null);
  const [edited, setEdited] = useState<readonly ZeedField[]>([]);
  const [saving, setSaving] = useState(false);
  const current = useRef<TreeDraft | null>(null);
  current.current = draft;
  const waiting = useMemo(() => (draft ? waitingTurns(ai.queue, draft.id) : []), [ai.queue, draft]);
  const kit = kitOf(options, draft?.details.kitId ?? '');

  /** Keeps the conversation once it holds anything; the engine never loses a reply the Mac sent meanwhile. */
  const persist = useCallback(
    (next: TreeDraft, always = false) => {
      // The next change in the same moment (a name, then a kind) builds on this one, not on what the screen last drew.
      current.current = next;
      setDraft(next);
      if (!tree || !named(next.details.name) || (!always && isEmpty(next, 0))) return;
      try {
        tree.saveTreeDraft(JSON.stringify(next));
      } catch {
        setError(es.newTree.draftError);
      }
    },
    [tree, setDraft, setError],
  );

  /** Reads the conversation as saved, with the replies the engine took into it. */
  const reread = useCallback(() => {
    const id = current.current?.id;
    if (!tree || !id) return;
    try {
      const saved = parseOptions(tree.newTreeOptions()).drafts.find((one) => one.id === id);
      if (saved) setDraft(saved);
    } catch {
      // What could not be read is read at the next turn.
    }
  }, [tree, setDraft]);

  useEffect(() => ai.onSent((sent) => {
    if (sent.workId !== current.current?.id) return;
    setEdited([]);
    reread();
  }), [ai, reread]);

  const setName = useCallback(
    (text: string) => {
      setNameText(text);
      const now = current.current;
      if (now && named(text)) persist({ ...now, details: { ...now.details, name: text.trim() } });
    },
    [persist, setNameText],
  );

  const chooseForm = useCallback(
    (kitId: string, form: string) => {
      const now = current.current;
      if (now) persist({ ...now, details: detailsOf(now.details, kitId, form) });
    },
    [persist],
  );

  const divide = useCallback(
    (levels: readonly SpeciesLevel[]) => {
      const now = current.current;
      if (now) persist({ ...now, details: { ...now.details, levels: levels.map(bare) } });
    },
    [persist],
  );

  const send = useCallback(
    async (question: string) => {
      const now = current.current;
      const text = question.trim();
      if (!tree || !ai.client || !now || !text || sending !== null || !named(now.details.name)) return false;
      setError(null);
      persist(now, true);
      setSending(text);
      setEdited([]);
      try {
        await ai.client.submit(discussCall(now, text), '');
      } catch {
        setError(es.newTree.replyError);
      } finally {
        setSending(null);
        ai.refresh();
        reread();
      }
      return true;
    },
    [tree, ai, sending, persist, reread, setError],
  );

  const editZeed = useCallback((key: ZeedField, value: string) => {
    const now = current.current;
    if (!now) return;
    setEdited((fields) => [...new Set([...fields, key])]);
    persist(withField(now, key, value));
  }, [persist]);

  const decide = useCallback((index: number, decision: RootDecision) => {
    const now = current.current;
    if (now) persist(withDecision(now, index, decision));
  }, [persist]);

  const create = useCallback(async () => {
    const now = current.current;
    if (!tree || !now || saving || !named(now.details.name)) return { created: false, reason: null };
    setSaving(true);
    setError(null);
    try {
      tree.createTree(JSON.stringify(now));
      ai.refresh();
      reload();
      // A new work is worth passing as a save is: it goes to the Mac with the sync that follows.
      notifySaved();
      return { created: true, reason: null };
    } catch (failure) {
      return { created: false, reason: createError(failure) };
    } finally {
      setSaving(false);
    }
  }, [tree, saving, ai, reload, setError]);

  const keep = useCallback(() => {
    const now = current.current;
    if (now && !isEmpty(now, waiting.length)) persist(now, true);
  }, [persist, waiting.length]);

  return {
    options,
    kit,
    draft,
    name,
    setName,
    chooseForm,
    locked: (draft?.turns.length ?? 0) > 0 || (draft?.roots.length ?? 0) > 0 || waiting.length > 0,
    divide,
    ready: !!kit && named(name) && !!draft?.details.form && complete(draft.details.levels ?? []),
    outline: kit && tree ? tree.newTreeOutline(kit.id) : false,
    manual,
    setManual,
    sending,
    waiting,
    standing: ai.standing,
    edited,
    error,
    saving,
    send,
    editZeed,
    decide,
    create,
    keep,
    discardWaiting: (id) => {
      ai.client?.discard(id);
      ai.refresh();
    },
    retryWaiting: (id) => {
      ai.client?.askAgain(id);
      ai.refresh();
      void ai.flush();
    },
  };
}

function readDrafts(tree: TreeSpace | null): readonly TreeDraft[] {
  if (!tree || typeof tree.newTreeOptions !== 'function') return [];
  try {
    return parseOptions(tree.newTreeOptions()).drafts;
  } catch {
    return [];
  }
}

/** The conversations kept to take up again, which the library offers to resume or discard, as the desktop's does. */
export function useTreeDrafts(): { readonly drafts: readonly TreeDraft[]; readonly discard: (id: string) => void } {
  const { space, reload } = useSpace();
  const tree = (space as unknown as TreeSpace | null | undefined) ?? null;
  // The space is read again when the new-tree screen keeps or creates something, and the drafts with it.
  const drafts = useEngine(() => readDrafts(tree), [tree]);
  const discard = useCallback(
    (id: string) => {
      try {
        tree?.discardTreeDraft(id);
      } finally {
        reload?.();
      }
    },
    [tree, reload],
  );
  return { drafts, discard };
}
