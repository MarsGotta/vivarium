import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { SpaceWork } from './space-work';
import { Waits } from '../../shared/waits';

/** Step 0: every work the folder holds, with the kit and the name each one gets, and the name of the space. Nothing is written before the author confirms. */
@Component({
  selector: 'vv-space-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiInput, SpaceWork, Waits],
  templateUrl: './space-step.html',
  styleUrl: './space-step.css',
})
export class SpaceStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn.space;
  protected readonly back = es.bringIn.back;
  protected readonly plan = computed(() => this.store.plan());
  /** The problem that stops the conversion, in words. */
  protected readonly problem = computed(() => {
    const problem = this.store.problem();
    return problem ? es.bringIn.problems[problem] : null;
  });
  protected readonly problemHeading = es.bringIn.problemHeading;
  protected readonly untouched = computed(() => this.listed(this.copy.untouched, this.plan()?.untouched));
  protected readonly guides = computed(() => this.listed(this.copy.guides, this.plan()?.guides));

  private listed(template: string, names: readonly string[] | undefined): string {
    return names && names.length > 0 ? fill(template, { names: names.join(', ') }) : '';
  }

  protected leaveOut(path: string): string {
    return fill(this.copy.leaveOut, { path });
  }

  protected setName(input: { value: string }): void {
    const name = input.value.trim();
    if (name !== this.plan()?.name.value) void this.store.setSpaceName(name);
  }
}
