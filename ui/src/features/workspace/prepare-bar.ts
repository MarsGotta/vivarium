import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { CommentsStore } from '../../state/comments.store';
import { WorkStore } from '../../state/work.store';

/** The slim line above the text: it opens the right panel on its Preparar tab. */
@Component({
  selector: 'vv-prepare-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    <button type="button" class="prepare-bar" (click)="open()">
      <ki-icon name="book-open" aria-hidden="true" />
      <strong>{{ copy.title }}</strong>
      <span class="vv-meta">{{ work.plans() ? copy.summary : copy.summaryNoPlan }}</span>
      <ki-icon class="chevron" name="chevron-right" aria-hidden="true" />
    </button>
  `,
  styleUrl: './prepare-bar.css',
})
export class PrepareBar {
  private readonly comments = inject(CommentsStore);
  protected readonly work = inject(WorkStore);
  protected readonly copy = es.prepare;

  protected open(): void {
    this.comments.tab.set('preparar');
    this.work.panelShown.set(true);
  }
}
