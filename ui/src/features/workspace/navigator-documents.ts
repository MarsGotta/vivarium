import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkDocument } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';

const ICONS = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' } as const;

/**
 * The work's documents at the top of the navigator, as Navegador draws them: the ones whose files exist,
 * each opening in the editor as a branch does, then the Cuaderno, which every work has and which opens in place
 * of the editor.
 */
@Component({
  selector: 'vv-navigator-documents',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip],
  templateUrl: './navigator-documents.html',
  styleUrl: './navigator-documents.css',
})
export class NavigatorDocuments {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.navigator;
  protected readonly names = es.documents;
  protected readonly notebook = es.notebook;
  protected readonly icons = ICONS;
  protected readonly documents = computed(() => this.store.work()?.documents ?? []);

  protected readonly notebookOpen = computed(() => this.store.roots.notebookOpen());

  protected openNotebook(): void {
    void this.store.openNotebook();
  }

  protected isCurrent(document: WorkDocument): boolean {
    return !this.notebookOpen() && this.store.current()?.id === document.id;
  }

  protected open(document: WorkDocument): void {
    void this.store.openBranch(document.id);
  }
}
