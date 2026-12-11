import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiToast, KiToaster } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';

/** The passing notice after a root is marked obsolete, with the way to take it back. */
@Component({
  selector: 'vv-root-retired',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiToast, KiToaster],
  templateUrl: './root-retired.html',
  styleUrl: './root-retired.css',
})
export class RootRetired {
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.roots.obsoleteDialog;

  protected text(name: string): string {
    return fill(this.copy.done, { name });
  }

  protected undo(): void {
    const retired = this.roots.retired();
    const known = retired && this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots.find((root) => root.id === retired.id) : undefined;
    if (known) void this.work.enterRoots(() => this.roots.reactivate(known));
  }
}
