// The templates of the tree she is in (P26): what is read of them and every change, which the engine can take back.
import type { TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { useCallback, useState } from 'react';

import { useSpace } from '../../../space/space-context';
import { useEngine } from '../../../space/use-fresh';
import { attempt } from '../../../space/roots-reads';
import { done, readHolds, readSpecies, readTemplates, type PagesSpace } from '../page/bridge';
import type { Toast } from '../page/session';
import { usePagesSpace } from '../page/use-root';
import type { ReviewedLike } from '../../../space/reviewed';

export interface Templates {
  readonly space: PagesSpace;
  readonly work: string;
  readonly templates: readonly TemplateView[];
  readonly species: string;
  /** The other trees a template can be copied to. */
  readonly trees: readonly { readonly id: string; readonly title: string }[];
  readonly toast: Toast | null;
  dismiss(): void;
  tell(text: string, undo?: boolean): void;
  /** Runs one write; false when it was refused, which she is told. */
  change(run: () => ReviewedLike): boolean;
  /** The payload of the last write. */
  write<T>(run: () => ReviewedLike): T | null;
}

export function useTemplates(work: string): Templates | null {
  const space = usePagesSpace();
  const { reading } = useSpace();
  const [round, setRound] = useState(0);
  const [toast, setToast] = useState<Toast | null>(null);
  const read = useEngine(
    () => (space ? attempt(() => ({ templates: readTemplates(space, work), species: readSpecies(space, work).title })) : null),
    [space, work],
    [round],
  );
  const dismiss = useCallback(() => setToast(null), []);
  if (!space || !read) return null;
  const write = <T,>(run: () => ReviewedLike): T | null => {
    try {
      return done<T>(run()) ?? (null as T | null);
    } catch {
      setToast({ text: es.templates.failed });
      return null;
    } finally {
      setRound((was) => was + 1);
    }
  };
  const undo = () => {
    setToast(null);
    write(() => space.undoTemplateChange(work));
  };
  return {
    space,
    work,
    ...read,
    trees: (reading?.works ?? []).filter((one) => one.id !== work && !one.archived && !one.missing),
    toast,
    dismiss,
    tell: (text, undoable) => setToast({ text, undo: undoable ? undo : undefined }),
    write,
    change: (run) => {
      try {
        done(run());
        return true;
      } catch {
        setToast({ text: es.templates.failed });
        return false;
      } finally {
        setRound((was) => was + 1);
      }
    },
  };
}

/** «Se queda en las 3 raíces que la tienen». */
export function keptWords(count: number): string {
  if (count === 0) return es.templates.keptNone;
  return count === 1 ? es.templates.keptOne : fill(es.templates.keptMany, { count: String(count) });
}

export function renamedWords(count: number, old: string, name: string): string {
  const said = count === 0 ? es.templates.renamedNone : count === 1 ? es.templates.renamedOne : es.templates.renamedMany;
  return fill(said, { old, name, count: String(count) });
}

export function rootsWith(state: Templates, template: TemplateView, property: string, holds: string): number {
  return attempt(() => readHolds(state.space, state.work, template.id, property, holds))?.roots ?? 0;
}

export function usedWords(uses: number): string {
  if (uses === 0) return es.templates.noRoots;
  return uses === 1 ? es.templates.oneRoot : fill(es.templates.manyRoots, { count: String(uses) });
}
