import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es } from '../../copy/es';
import { Wait } from '../../shared/wait';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { NotebookFailed } from './notebook-failed';

/**
 * Decisiones or Revisiones while its list is on the way: its own heading and what it is for, where the page has them, over the gaps
 * the board draws. Nothing moves when the list comes.
 */
@Component({
  selector: 'vv-notebook-wait',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NotebookFailed, Wait],
  template: `
    <div class="sheet" data-alone>
      <div class="column">
        <vv-notebook-failed />
        <h1>{{ page().name }}</h1>
        <p class="lead">{{ page().hint }}</p>
        @if (!store.loaded() && !store.data.error()) {
          <vv-wait class="wait" shape="notebook" [label]="copy.loading" (retry)="store.reload()" />
        }
      </div>
    </div>
  `,
  styleUrls: ['./notebook-pages.css', './notebook-detail.css'],
  styles: '.wait { margin-top: var(--vv-s5); }',
})
export class NotebookWait {
  readonly kind = input.required<'decision' | 'revision'>();
  protected readonly store = inject(NotebookStore);
  protected readonly copy = es.notebook;
  protected readonly page = computed(() => es.notebook.sections[this.kind()]);
}
