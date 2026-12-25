import { ChangeDetectionStrategy, Component, effect, inject, input, untracked } from '@angular/core';
import { addToRoot as copy } from '../../copy/add-to-root';
import { fill } from '../../copy/es';
import type { PartAddition } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';

/** What a mark in the margin says when she rests on it. */
function said(addition: PartAddition): string {
  const values = { name: addition.name, field: addition.field, saved: addition.saved };
  return fill(addition.field ? copy.mark : copy.markAlias, values);
}

/** Keeps the marks of the open part's margin as its roots say now. It draws nothing of its own. */
@Component({
  selector: 'vv-root-marks',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '',
})
export class RootMarks {
  readonly serial = input(0);
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);

  constructor() {
    effect((onCleanup) => {
      const work = this.work.work()?.id;
      const part = this.work.loaded()?.view.id;
      this.serial();
      if (!work || !part || this.work.roots.active()) return;
      let active = true;
      onCleanup(() => { active = false; });
      untracked(() => void this.engine.partAdditions(work, part).then((found) => {
        if (active) this.bridge.editor?.showRootMarks(found.map((one) => ({ words: one.words, label: said(one) })));
      }).catch(() => undefined));
    });
  }
}
