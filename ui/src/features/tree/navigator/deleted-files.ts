import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { DeletedFile } from '../../../engine/bindings';
import { versionDay } from '../../../rules/writing/versions';
import { VersionsStore } from '../../../state/writing/versions.store';
import { WorkspaceStore } from '../../../state/shell/workspace.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

/** The foot of the tree: «Borrados», a row that opens out to the branches and roots the author deleted, each with «Recuperar». */
@Component({
  selector: 'vv-deleted-files',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './deleted-files.html',
  styleUrl: './deleted-files.css',
})
export class DeletedFiles {
  protected readonly history = inject(VersionsStore);
  protected readonly workspace = inject(WorkspaceStore);
  protected readonly session = inject(EditorSessionStore);
  protected readonly copy = es.branchDeleted;
  protected readonly open = this.workspace.deletedOpen;
  protected readonly problem = signal<'taken' | 'failed' | null>(null);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private wasOpen = false;

  constructor() {
    // Whatever opens the group (its own heading, «Ver Borrados»), the lateral scrolls until the heading and its rows stand whole above the foot.
    afterRenderEffect(() => {
      const open = this.open();
      this.history.deleted();
      if (open && !this.wasOpen) this.host.nativeElement.querySelector('.deleted')?.scrollIntoView({ block: 'nearest' });
      this.wasOpen = open;
    });
  }

  protected recover(file: DeletedFile): void {
    this.problem.set(null);
    void this.history.recoverDeleted(file.id).then((outcome) => this.problem.set(outcome === 'done' ? null : outcome));
  }

  /** The name wraps at «›», never inside «Parte (IV)». */
  /** A long name is cut in its middle: the start gives way and «› Parte (IV)», the part that tells parts apart, stays. */
  protected head(file: DeletedFile): string {
    const at = file.name.lastIndexOf(' › ');
    return at < 0 ? file.name : file.name.slice(0, at);
  }

  protected tail(file: DeletedFile): string {
    const at = file.name.lastIndexOf(' › ');
    return at < 0 ? '' : file.name.slice(at);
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
