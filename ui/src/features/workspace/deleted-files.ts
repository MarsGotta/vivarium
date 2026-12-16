import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { DeletedFile } from '../../engine/bindings';
import { versionDay } from '../../rules/versions';
import { WorkStore } from '../../state/work.store';

/** The foot of the tree: «Borrados», a row that opens out to the branches and roots the author deleted, each with «Recuperar». */
@Component({
  selector: 'vv-deleted-files',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './deleted-files.html',
  styleUrl: './deleted-files.css',
})
export class DeletedFiles {
  protected readonly store = inject(WorkStore);
  protected readonly copy = es.branchDeleted;
  protected readonly open = signal(false);
  protected readonly problem = signal<'taken' | 'failed' | null>(null);

  protected recover(file: DeletedFile): void {
    this.problem.set(null);
    void this.store.recoverDeleted(file.id).then((outcome) => this.problem.set(outcome === 'done' ? null : outcome));
  }

  /** The name wraps at «›», never inside «Parte (IV)». */
  protected shown(file: DeletedFile): string {
    return file.name.split(' › ').map((place) => place.replace(/ /g, '\u00a0')).join(' › ');
  }

  protected recoverLabel(file: DeletedFile): string {
    return fill(this.copy.restoreOne, { label: file.name });
  }

  /** «Raíz · ayer», «Rama · 4 dic»: what it was and when it went. */
  protected detail(file: DeletedFile): string {
    const day = versionDay(file.at, Math.floor(Date.now() / 1000)).toLocaleLowerCase('es');
    return `${this.copy.kind[file.kind]} · ${day}`;
  }
}
