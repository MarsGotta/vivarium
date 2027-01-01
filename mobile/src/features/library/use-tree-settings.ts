// What «Ajustes del árbol» reads and changes: the species of one work, each change saved at once with «Deshacer».
import { useMemo, useState } from 'react';
import type { KitChoice, NewTreeOptions, SpeciesEdit, SpeciesView, WorkViews } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import type { LevelDraft } from '@ui/rules/tree/level-form';
import { complete } from '@ui/rules/tree/level-form';
import { chainOf } from '@ui/rules/tree/level-words';
import { aboveQuestion, dropQuestion, levelAbove, swapQuestion, type Question } from '@ui/rules/tree/tree-questions';

import { useNotice } from '../../ui/board';
import { useSpace } from '../../space/space-context';
import { speciesOf } from '../../space/words';
import { useRemade } from '../../platform/use-remade';

interface Outcome {
  readonly tag: string;
}

const copy = es.treeSettings;

function done(result: Outcome): void {
  if (result.tag !== 'Done') throw new Error('refused');
}

function read<T>(ask: () => string): T | null {
  try {
    return JSON.parse(ask()) as T;
  } catch {
    return null;
  }
}

function useTree(work: string) {
  const { space, reading } = useSpace();
  const view = reading?.views[work];
  const species = useRemade<SpeciesView | null>(() => (space ? speciesOf(space, work) : null), [space, work], [reading]);
  const views = useRemade<WorkViews | null>(() => (space ? read<WorkViews>(() => space.workViews(work)) : null), [space, work], [reading]);
  const levels = useMemo(() => {
    if (!species) return [];
    return species.own ? species.levels : chainOf(species.levels, view?.types ?? []);
  }, [species, view]);
  return { space, view, species, views, levels };
}

type Tree = ReturnType<typeof useTree>;

/** The rows as she types in them: the tree's own until she touches one. */
function useDrafts(levels: Tree['levels']) {
  const [typed, setTyped] = useState<{ readonly of: Tree['levels']; readonly drafts: readonly LevelDraft[] } | null>(null);
  const drafts = typed?.of === levels ? typed.drafts : levels.map((one) => ({ ...one, proposed: false }));
  return { drafts, setDrafts: (next: readonly LevelDraft[]) => setTyped({ of: levels, drafts: next }) };
}

function useSaving(work: string, tree: Tree) {
  const { notice, say, hush } = useNotice();
  const [failed, setFailed] = useState('');
  const attempt = (change: () => void, why: string = copy.failed): boolean => {
    setFailed('');
    try {
      change();
      return true;
    } catch {
      setFailed(why);
      return false;
    }
  };
  const offer = (text: string, undo: () => void) => say({ text, done: true, action: copy.undo, act: undo });
  const save = (edit: SpeciesEdit) => done(tree.space!.setSpecies(work, JSON.stringify(edit)));
  const change = (edit: SpeciesEdit, back: SpeciesEdit, text: string = copy.saved) => {
    if (attempt(() => save(edit))) offer(text, () => attempt(() => save(back)));
  };
  /** A level put on or taken away goes back as the engine remembers it, unless something was written since. */
  const offerLevel = (text: string) => offer(text, () => attempt(() => done(tree.space!.undoLevel(work)), copy.written));
  return { notice, hush, failed, attempt, save, change, offerLevel };
}

type Saving = ReturnType<typeof useSaving>;

function renaming(drafts: readonly LevelDraft[], tree: Tree, saving: Saving): void {
  const before = [...tree.levels];
  if (!complete(drafts)) return;
  const next = drafts.map(({ id, singular, plural, gender, numbered }) => ({ id, singular: singular.trim(), plural, gender, numbered }));
  if (JSON.stringify(next) === JSON.stringify(before)) return;
  const renamed = next.find((one, at) => one.singular !== before[at]?.singular);
  const text = renamed ? fill(copy.renamed, { plural: renamed.plural.toLocaleLowerCase('es') }) : copy.saved;
  saving.change({ levels: next }, { levels: before }, text);
}

type Ask = (question: Question | null) => void;

function adding(work: string, drafts: readonly LevelDraft[], tree: Tree, saving: Saving, ask: Ask): void {
  const over = levelAbove(drafts);
  const run = async () => {
    if (saving.attempt(() => done(tree.space!.addLevel(work, JSON.stringify(over))))) saving.offerLevel(copy.added);
  };
  const asked = aboveQuestion(drafts, tree.view?.nodes ?? [], over);
  if (asked) ask({ ...asked, run });
  else void run();
}

function removing(work: string, at: number, drafts: readonly LevelDraft[], tree: Tree, saving: Saving, ask: Ask): void {
  const gone = drafts[at];
  if (!gone) return;
  const note = fill(agree(copy.drop.note, gone.gender === 'feminine' ? 'feminine' : 'masculine'), { plural: gone.plural.toLocaleLowerCase('es') });
  const run = async () => {
    if (saving.attempt(() => done(tree.space!.removeLevel(work, gone.id, note)), copy.drop.refused)) saving.offerLevel(copy.removed);
  };
  const asked = dropQuestion(drafts, tree.view?.nodes ?? [], at);
  if (asked) ask({ ...asked, run });
  else void run();
}

function swapping(species: string, tree: Tree, saving: Saving, ask: Ask): void {
  const known: KitChoice | undefined = read<NewTreeOptions>(() => tree.space!.newTreeOptions())?.kits.find((kit) => kit.id === species);
  ask({ ...swapQuestion(species, known), run: async () => void saving.attempt(() => saving.save({ species })) });
}

export function useTreeSettings(work: string) {
  const tree = useTree(work);
  const { drafts, setDrafts } = useDrafts(tree.levels);
  const saving = useSaving(work, tree);
  const [question, setQuestion] = useState<Question | null>(null);
  return {
    species: tree.species,
    views: tree.views,
    drafts,
    setDrafts,
    question,
    closeQuestion: () => setQuestion(null),
    notice: saving.notice,
    hush: saving.hush,
    failed: saving.failed,
    change: saving.change,
    rename: (next: readonly LevelDraft[] = drafts) => renaming(next, tree, saving),
    addLevel: () => adding(work, drafts, tree, saving, setQuestion),
    removeLevel: (at: number) => removing(work, at, drafts, tree, saving, setQuestion),
    swap: (species: string) => swapping(species, tree, saving, setQuestion),
  };
}

export type TreeSettingsState = ReturnType<typeof useTreeSettings>;
