import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { archivedLine, treeLine } from '../../rules/library/library';
import { TreesStore } from '../../state/library/trees.store';

/** «Archivados»: the trees the author put away, which stay whole in their folders (BibliotecaArchivados). */
@Component({
  selector: 'vv-archived-trees',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    @if (works().length > 0) {
      <p class="note">{{ copy.archivedNote }}</p>
      @for (work of works(); track work.id) {
        <article class="row" [attr.data-tree]="work.id">
          <h2>{{ work.title }}</h2>
          <span class="line">{{ line(work) }}</span>
          <span class="line">{{ day(work) }}</span>
          <span class="ways">
            <ki-button variant="secondary" size="xs" (click)="trees.recover(work)">{{ copy.recover }}</ki-button>
            <ki-button variant="quaternary" size="xs" (click)="trees.ask(work)">{{ copy.remove }}</ki-button>
          </span>
        </article>
      }
    } @else {
      <div class="none">
        <ki-icon name="archive" aria-hidden="true" />
        <h2>{{ copy.noneArchived }}</h2>
        <p>{{ copy.noneArchivedNote }}</p>
      </div>
    }
  `,
  styles: `
    :host { display: block; }
    .note { margin: 0 0 14px; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .row { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) 250px 160px auto; gap: 16px; align-items: center; min-height: 52px; border-top: 1px solid var(--vv-line); }
    h2 { min-width: 0; margin: 0; font-family: var(--vv-font-prose); font-size: 18px; line-height: 24px; font-weight: 500; }
    .line { font-size: 12px; line-height: 18px; color: var(--vv-ink-3); }
    .ways { display: flex; gap: 4px; }
    .none { max-width: 300px; margin: 72px auto 0; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .none ki-icon { width: 20px; height: 20px; color: var(--vv-ink-3); }
    .none h2 { margin: 8px 0 6px; font-family: inherit; font-size: 15px; line-height: 22px; font-weight: 600; color: var(--vv-ink); }
    .none p { margin: 0; }
  `,
})
export class ArchivedTrees {
  readonly works = input.required<readonly WorkSummary[]>();
  protected readonly trees = inject(TreesStore);
  protected readonly copy = es.library;
  protected readonly line = (work: WorkSummary) => treeLine(work, true);
  protected readonly day = archivedLine;
}
