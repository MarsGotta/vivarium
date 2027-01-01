// «Añadir a una raíz» (P21): the words she has selected, or the name of a root to make, through their steps. The text is saved
// first, so that what is kept is what the file says; every write is the engine's, the desktop's own.
import { useCallback, useRef, useState, type RefObject } from 'react';
import type { AdditionAs, AdditionOptions, AdditionOutcome, AdditionRoot, AdditionSource, AdditionTarget, Discoveries, DiscoveryChange, DiscoveryReceipt, Resolution } from '@engine/bindings';
import { addToRoot as copy } from '@ui/copy/add-to-root';
import { fill } from '@ui/copy/es';
import { asName, learnedAt, type LearnedAt } from '@ui/rules/roots/add-to-root';

import { useLaunchStep } from '../../platform/launch-step';
import { attempt } from '../../space/roots-reads';

import type { ReviewPorts, SavedText } from '../../editor/part-ports';

export type AdditionStep =
  | { name: 'choose' }
  | { name: 'saved' }
  | { name: 'keep'; root: AdditionRoot; target: AdditionTarget; at: LearnedAt | null }
  | { name: 'new'; typed: string };

export interface Added {
  /** What can be taken back, and the root it went to. */
  readonly id: string;
  readonly rootId: string;
  readonly name: string;
}

export interface Conflict {
  readonly field: string;
  readonly existing: string;
  readonly existingFrom: string | null;
  /** The part the change can start from, when the source is one. */
  readonly since: string | null;
}

export interface Asked {
  readonly source: AdditionSource;
  readonly options: AdditionOptions;
  readonly step: AdditionStep;
  readonly conflict: Conflict | null;
}

/** What «Añadir a una raíz» needs of where it is asked from: a part being written, or a note. */
export type AdditionPorts = Pick<ReviewPorts, 'space' | 'work' | 'part'> & { readonly saver: RefObject<Pick<SavedText, 'flush' | 'state'> | null> };

export function useAddition(ports: AdditionPorts, onOpenRoot: (rootId: string) => void, changed: () => void, onComment: () => void) {
  const [asked, setAsked] = useState<Asked | null>(null);
  const [toast, setToast] = useState<{ text: string; added: Added | null } | null>(null);
  const [failed, setFailed] = useState(false);
  const busy = useRef(false);
  const { space, work, part, saver } = ports;

  /** Opens on the words selected, or straight on a new root when `create` is its name. `document` is where they are, when it is only just known. */
  const open = useCallback(
    async (words: string, create: string | null = null, title: string | null = null, document: string = part) => {
      if (!space || (create === null && !words.trim())) return;
      await saver.current?.flush();
      if (saver.current?.state === 'unsaved') return setToast({ text: copy.failed, added: null });
      const source: AdditionSource = { document, words: words.trim(), blockId: null, fromAi: false, title };
      try {
        const options = JSON.parse(space.additionOptions(work, JSON.stringify(source))) as AdditionOptions;
        const step: AdditionStep = create !== null ? { name: 'new', typed: create } : options.saved ? { name: 'saved' } : { name: 'choose' };
        setFailed(false);
        setToast(null);
        setAsked({ source, options, step, conflict: null });
      } catch {
        setToast({ text: copy.failed, added: null });
      }
    },
    [space, work, part, saver],
  );

  const move = useCallback((step: AdditionStep) => {
    setFailed(false);
    setAsked((was) => (was ? { ...was, step, conflict: null } : null));
  }, []);

  const choose = useCallback(
    (root: AdditionRoot) => {
      if (!space) return;
      try {
        const target = JSON.parse(space.additionTarget(work, root.id)) as AdditionTarget;
        const read = target.learns ? attempt(() => JSON.parse(space.discoveries(work)) as Discoveries) : null;
        move({ name: 'keep', root, target, at: learnedAt(read, asked?.source.document ?? '') });
      } catch {
        setFailed(true);
      }
    },
    [space, work, asked, move],
  );

  const close = useCallback(() => setAsked(null), []);

  const answered = useCallback(
    (outcome: AdditionOutcome, openIt: boolean) => {
      if (outcome.kind === 'conflict') return setAsked((was) => (was ? { ...was, conflict: outcome } : null));
      setAsked(null);
      if (outcome.kind === 'added') {
        changed();
        setToast({ text: fill(copy.added, { name: outcome.name }), added: outcome });
      }
      if (openIt) onOpenRoot(outcome.rootId);
    },
    [changed, onOpenRoot],
  );

  /** One write at a time; what the engine refuses is said, and nothing is written. */
  const write = useCallback(
    (run: () => string, openIt: boolean) => {
      if (busy.current) return;
      busy.current = true;
      setFailed(false);
      try {
        answered(JSON.parse(run()) as AdditionOutcome, openIt);
      } catch {
        setFailed(true);
      } finally {
        busy.current = false;
      }
    },
    [answered],
  );

  const add = useCallback(
    (keep: AdditionAs, text: string, openIt: boolean, resolution: Resolution | null = null) => {
      if (!space || asked?.step.name !== 'keep') return;
      const request = { source: asked.source, rootId: asked.step.root.id, keep, text, resolution };
      write(() => space.addToRoot(work, JSON.stringify(request)), openIt);
    },
    [space, work, asked, write],
  );

  const create = useCallback(
    (name: string, typeId: string, alias: boolean, openIt: boolean) => {
      if (!space || !asked || !name.trim()) return;
      write(() => space.createAdditionRoot(work, JSON.stringify({ source: asked.source, name: name.trim(), typeId, alias })), openIt);
    },
    [space, work, asked, write],
  );

  /** A moment that happens here is kept by «Descubrimientos»' own writer, and taken back as any addition is. */
  const reach = useCallback(
    (change: DiscoveryChange, openIt: boolean) => {
      if (!space || asked?.step.name !== 'keep') return;
      const { root } = asked.step;
      write(() => {
        const receipt = JSON.parse(space.changeDiscovery(work, root.id, JSON.stringify(change))) as DiscoveryReceipt;
        return JSON.stringify({ kind: 'added', id: receipt.undo, rootId: root.id, name: root.name });
      }, openIt);
    },
    [space, work, asked, write],
  );

  // For a screenshot launch only: the card over words, and its steps.
  useLaunchStep('add-to-root', (words) => void open(words), Boolean(space && part));
  useLaunchStep('add-choose', (id) => {
    const root = asked?.options.roots.find((one) => one.id === id);
    if (root) choose(root);
  }, asked?.step.name === 'choose');
  useLaunchStep('add-new', () => move({ name: 'new', typed: asName(asked?.source.words ?? '') }), asked?.step.name === 'choose');

  const undo = useCallback(() => {
    const added = toast?.added;
    if (!space || !added) return;
    try {
      space.undoAddition(work, added.id);
      setToast(null);
      changed();
    } catch {
      setToast({ text: copy.undoFailed, added: null });
    }
  }, [space, work, toast, changed]);

  return {
    asked,
    toast,
    failed,
    open,
    choose,
    add,
    reach,
    create,
    undo,
    close,
    /** From choosing: a new root, named as she wrote or after the words. */
    newRoot: (typed: string) => move({ name: 'new', typed: typed || asName(asked?.source.words ?? '') }),
    back: () => move({ name: 'choose' }),
    openRoot: (rootId: string) => {
      setAsked(null);
      setToast(null);
      onOpenRoot(rootId);
    },
    dismiss: () => setToast(null),
    /** «Dejar la ficha y poner un comentario en la frase»: nothing is written in the root. */
    comment: () => {
      setAsked(null);
      onComment();
    },
  };
}

export type AdditionController = ReturnType<typeof useAddition>;
