import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { SpaceStore } from '../../state/space.store';
import { Waits } from '../../shared/waits';

/**
 * The folder given at launch has no vivarium.yml at its root: nothing is opened and nothing is created
 * until the author allows it, and then only the marker and a repository that keeps versions.
 */
@Component({
  selector: 'vv-not-a-space',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, Waits],
  templateUrl: './not-a-space.html',
  styleUrl: './not-a-space.css',
})
export class NotASpace {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.notASpace;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected async create(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      this.space.apply(await this.engine.createSpaceHere());
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
