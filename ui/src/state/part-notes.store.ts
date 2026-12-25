import { computed, DestroyRef, inject, Injectable, resource, signal } from '@angular/core';
import type { OutlineUnit, OutlineView } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { unitFoot } from '../rules/outline-views';
import { WorkStore } from './work.store';

/** What the work's outline says of a part: its name, the sentence about what happens in it, and where it stands. */
export interface PartNote {
  readonly title: string;
  readonly line: string;
  readonly state: string;
}

/**
 * The outline's sentence about each part, the same one in every view that points at a part. Provided by the view that shows it,
 * so that it is read only while such a view is open. A work with no outline, or a part it does not name, has none.
 */
@Injectable()
export class PartNotesStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly revision = signal(0);
  private readonly listening = this.listen();
  private readonly outline = resource({
    params: () => {
      const work = this.work.work();
      const document = work?.documents.find((candidate) => candidate.kind === 'outline');
      return work && document ? { work: work.id, id: document.id, revision: this.revision() } : undefined;
    },
    loader: async ({ params }) => {
      await this.listening;
      const view = await this.engine.documentView(params.work, params.id).then((data) => data.view, () => null);
      return view?.kind === 'outline' ? view.outline : null;
    },
  });
  private readonly notes = computed(() => {
    const view = this.outline.hasValue() ? this.outline.value() : null;
    return new Map(view ? unitsOf(view).map((unit) => [unit.id, noteOf(unit, view)] as const) : []);
  });

  note(part: string): PartNote | null {
    return this.notes().get(part) ?? null;
  }

  private async listen(): Promise<void> {
    const destroy = inject(DestroyRef);
    const stop = await this.engine.onGraphChanged((work) => {
      if (!destroy.destroyed && work === this.work.work()?.id) this.revision.update((value) => value + 1);
    }).catch(() => undefined);
    if (destroy.destroyed) stop?.();
    else if (stop) destroy.onDestroy(stop);
  }
}

function unitsOf(view: OutlineView): OutlineUnit[] {
  return view.stations.flatMap((station) => station.units);
}

function noteOf(unit: OutlineUnit, view: OutlineView): PartNote {
  return { title: unit.title, line: unit.line.map((run) => run.text).join('').trim(), state: unitFoot(unit, view) };
}
