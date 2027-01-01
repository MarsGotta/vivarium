import { ChangeDetectionStrategy, Component, input, computed, inject } from '@angular/core';
import { es, fill } from '../../../copy/es';
import { CapsScope } from './caps-scope';
import { RulesStore } from '../../../state/voice/rules.store';
import { SpaceStore } from '../../../state/library/space.store';

/** «Topes y dialecto»: the author's caps, shared and per work, as rows she edits and a dialect she chooses; the file keeps its lines. */
@Component({
  selector: 'vv-caps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CapsScope],
  templateUrl: './caps.html',
  styleUrl: './rules.css',
  host: { '[class.vv-window]': '!framed()', '[class.framed]': 'framed()', '(keydown.escape)': 'rules.hide()' },
})
export class CapsScreen {
  /** Whether it stands in the centre of the workspace, with the lateral and the bar of the work. */
  readonly framed = input(false);
  protected readonly rules = inject(RulesStore);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.caps;
  protected readonly common = es.rules;
  protected readonly author = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });
  protected refusal(): string | null {
    const detail = this.rules.refusal();
    return detail === null ? null : fill(this.copy.invalid, { detail });
  }
}
