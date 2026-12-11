import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ArchivedBranch } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';

/** The foot of the tree: «Archivadas», a row that opens out to the branches put away, each with «Desarchivar». */
@Component({
  selector: 'vv-archived-branches',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './archived-branches.html',
  styleUrl: './archived-branches.css',
})
export class ArchivedBranches {
  protected readonly store = inject(WorkStore);
  protected readonly copy = es.branchArchive;
  protected readonly open = signal(false);
  protected readonly failed = signal(false);

  protected restore(branch: ArchivedBranch): void {
    this.failed.set(false);
    void this.store.restoreBranch(branch.id).then((done) => this.failed.set(!done));
  }

  protected restoreLabel(branch: ArchivedBranch): string {
    return fill(this.copy.restoreOne, { label: branch.name ?? branch.label });
  }
}
