import { ChangeDetectionStrategy, Component, effect, inject, input, untracked } from '@angular/core';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import type { PartAddition } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { RootStore } from '../../../state/roots/root.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** What a mark in the margin is called, and what its card shows. */
function said({ words, name, field, saved }: PartAddition) {
  const values = { name, field, saved };
  const label = fill(field ? copy.mark : copy.markAlias, values);
  return { words, name, label, kept: field ? fill(copy.markKept, values) : saved };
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
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly bridge = inject(EditorBridge);

  constructor() {
    effect((onCleanup) => {
      const work = this.openWork.id();
      const part = this.session.loaded()?.view.id;
      this.serial();
      if (!work || !part || this.roots.active()) return;
      let active = true;
      onCleanup(() => { active = false; });
      untracked(() => void this.engine.partAdditions(work, part).then((found) => {
        if (active) this.bridge.editor?.selection.showRootMarks(found.map(said));
      }).catch(() => undefined));
    });
  }
}
