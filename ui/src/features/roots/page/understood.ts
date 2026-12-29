import { type Signal, computed, inject, resource } from '@angular/core';
import { Engine } from '../../../engine/engine.service';
import { sameName } from '../../../rules/properties';
import { understoodLine } from '../../../rules/understood';
import { RootStore } from '../../../state/root.store';
import { WorkStore } from '../../../state/work.store';

/**
 * «Se entiende: hacia 1920», or that it stays as text: what the engine reads in a moment being written, for the field of the
 * kit that keeps it (E162). Nothing to read gives no line.
 */
export function injectUnderstood(name: () => string, words: () => string | undefined): Signal<string | null> {
  const engine = inject(Engine);
  const roots = inject(RootStore);
  const work = inject(WorkStore);
  const understanding = resource({
    params: () => {
      const workId = work.work()?.id;
      const key = roots.view()?.fields.find((row) => sameName(row.field.property ?? row.field.label, name()))?.field.key;
      const text = words();
      return workId && key && text !== undefined ? { workId, key, text } : undefined;
    },
    loader: ({ params }) => engine.understandDate(params.workId, params.key, params.text),
  });
  return computed(() => (understanding.hasValue() ? understoodLine(understanding.value()) : null));
}
