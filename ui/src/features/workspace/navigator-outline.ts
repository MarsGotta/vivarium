import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { documentName } from '../../rules/outline-views';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { DOCUMENT_ICONS, documentOf, isDocumentCurrent } from './navigator-places';

/** The Escaleta, which heads the branches of the lateral when the work has one. */
@Component({
  selector: 'vv-navigator-outline',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (outline(); as document) {
      <button type="button" class="vv-row vv-row-link" data-document="outline" [attr.aria-current]="current() ? 'page' : null" (click)="open()">
        <ki-icon [name]="icon" aria-hidden="true" />{{ name() }}
      </button>
    }
  `,
  styleUrl: './navigator-mode.css',
})
export class NavigatorOutline {
  private readonly store = inject(WorkStore);
  private readonly views = inject(WorkspaceViews);
  private readonly metrics = inject(MetricsStore);
  protected readonly icon = DOCUMENT_ICONS.outline;
  /** What the work calls its outline: its kit's word, or the author's (P19). */
  protected readonly name = computed(() => documentName(this.store.work()?.documents, 'outline'));
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();

  protected outline(): ReturnType<typeof documentOf> {
    return documentOf(this.store, 'outline');
  }

  protected current(): boolean {
    const document = this.outline();
    return document !== null && isDocumentCurrent(this.store, this.views, this.metrics, document);
  }

  protected open(): void {
    const document = this.outline();
    if (document) void this.store.openBranch(document.id).then(() => this.opened.emit());
  }
}
