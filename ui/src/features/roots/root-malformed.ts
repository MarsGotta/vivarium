import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/** The alert of a root whose header cannot be used, with what the author can do about it (EstadosRaiz «Raíz mal formada»). */
@Component({
  selector: 'vv-root-malformed',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, KiMenu, KiMenuItem, Waits],
  templateUrl: './root-malformed.html',
})
export class RootMalformed {
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.roots;
  protected readonly fault = computed(() => this.roots.view()?.fault ?? null);
  protected readonly types = computed(() => this.roots.catalogue.hasValue() ? this.roots.catalogue.value().types : []);
  protected readonly fileIssue = signal(false);

  protected chooseType(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    void this.work.enterRoots(async () => {
      await this.roots.setType(value);
    });
  }

  /** The author's own editor opens the file; Vivarium neither reads nor writes it meanwhile. */
  protected async openFile(): Promise<void> {
    const workId = this.work.work()?.id;
    const rootId = this.roots.view()?.summary.id;
    if (!workId || !rootId) return;
    this.fileIssue.set(false);
    try {
      await this.engine.openInDefaultApp({ kind: 'root', workId, rootId });
    } catch {
      this.fileIssue.set(true);
    }
  }
}
