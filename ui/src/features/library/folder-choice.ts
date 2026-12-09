import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { SpaceStore } from '../../state/space.store';

/** The sheet of the first start: where the author's trees live, with the one way that works today, an existing folder. */
@Component({
  selector: 'vv-folder-choice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './folder-choice.html',
  styleUrl: './folder-choice.css',
})
export class FolderChoice {
  private readonly space = inject(SpaceStore);
  protected readonly copy = es.firstStart;
  private readonly asking = signal(false);

  protected async choose(): Promise<void> {
    if (this.asking()) return;
    this.asking.set(true);
    try {
      await this.space.choose();
    } finally {
      this.asking.set(false);
    }
  }
}
