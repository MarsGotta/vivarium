import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiButton, KiIcon, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';

/** The name of the work: read from the folder's index, or from its name, and the author's to change before applying. */
@Component({
  selector: 'vv-bring-in-work-title',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiInput],
  templateUrl: './work-title.html',
  styleUrl: './work-title.css',
})
export class WorkTitle {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly work = signal('');
  protected readonly renaming = signal(false);

  protected rename(): void {
    this.work.set(this.store.view()?.title ?? '');
    this.renaming.set(true);
  }

  protected async save(): Promise<void> {
    if (await this.store.setTitle(this.work().trim())) this.renaming.set(false);
  }
}
