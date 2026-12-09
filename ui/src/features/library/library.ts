import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiCard } from '@kimen/angular';
import { es } from '../../copy/es';
import { SpaceStore } from '../../state/space.store';
import { WorkStore } from '../../state/work.store';
import { FolderChoice } from './folder-choice';

/** The author space and its works, as the library draws them: only what works today. */
@Component({
  selector: 'vv-library',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FolderChoice, KiBadge, KiCard],
  templateUrl: './library.html',
  styleUrl: './library.css',
})
export class Library {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;

  protected readonly folder = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });

  /** No folder was given and none was chosen before: the library has nothing to show but the way to choose one. */
  protected readonly firstStart = computed(() => this.space.status()?.kind === 'none');

  protected readonly works = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.works : [];
  });

  protected open(id: string): void {
    void this.work.openWork(id);
  }
}
